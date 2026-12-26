//! Panneau rapide : petite fenêtre ouverte par un clic sur l'icône de la
//! zone de notification : batterie, puis ce que l'utilisateur a choisi dans
//! `panneau.txt` (page Paramètres) : contrôle du bruit, curseur, profil
//! personnalisé, quatre scènes au plus ; anti-vent toujours. Client du
//! service comme la fenêtre principale, avec les mêmes règles : rien n'est
//! envoyé si la valeur est déjà celle du casque, le curseur attend 350 ms
//! sans mouvement. Il se ferme quand il perd le focus.

use momentum_core::i18n::{tr, trf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use momentum_client::media::{self, MediaAction};
use momentum_client::{Command, Snapshot};
use momentum_core::device::NoiseModeRequest;
use momentum_core::quick_panel::PanelPrefs;
use momentum_core::{hotkeys, paths, viewmodel};
use windows_reactor::*;

use crate::app::{Incoming, Listening, Requests, replaces_level, spawn_service};
use crate::desktop;

const SETTLE: Duration = Duration::from_millis(350);

#[derive(Clone, Debug)]
pub enum PanelMsg {
    Service(Arc<Mutex<Option<Incoming>>>),
    /// Placement de la fenêtre (essai numéro n).
    Place(u32),
    NoiseMode(Option<usize>),
    Level(f64),
    Settled(u64),
    AntiWind(bool),
    Profile(bool),
    Scene(String),
    /// Lecteurs multimédia du PC (pas le casque).
    Media(MediaAction),
    /// Fin d'une action multimédia ; le motif si elle a échoué.
    MediaDone(Option<String>),
    OpenWindow,
}

/// Demandes du panneau, dont la valeur du curseur ANC qui attend la fin du
/// geste. Un mode ou une scène choisis entre-temps la remplacent (`SetLevel`
/// remettrait le mode Personnalisé), une autre connexion l'annule, et la
/// fermeture du panneau l'envoie sans attendre.
struct Outbox {
    commands: Sender<(Command, u64)>,
    level: Option<u8>,
    /// Connexion au casque inscriptible (`None` : rien ne part).
    session: Option<u64>,
}

impl Outbox {
    fn new(commands: Sender<(Command, u64)>) -> Self {
        Self {
            commands,
            level: None,
            session: None,
        }
    }

    fn sync(&mut self, session: Option<u64>) {
        if self.session != session {
            self.level = None;
        }
        self.session = session;
    }

    /// `true` : la demande est partie.
    fn send(&mut self, command: Command) -> bool {
        let Some(session) = self.session else {
            return false;
        };
        if replaces_level(&command) {
            self.level = None;
        }
        self.commands.send((command, session)).is_ok()
    }

    /// Envoie la valeur du curseur en attente, s'il y en a une.
    fn settle(&mut self) -> bool {
        self.level
            .take()
            .is_some_and(|level| self.send(Command::SetLevel(level)))
    }
}

impl Drop for Outbox {
    fn drop(&mut self) {
        self.settle();
    }
}

pub struct Panel {
    snapshot: Snapshot,
    service_error: Option<String>,
    busy: bool,
    requests: Requests,
    incoming: Arc<Mutex<Receiver<Incoming>>>,
    /// Le panneau fermé, plus rien n'interroge le service pour lui.
    _listening: Listening,
    outbox: Outbox,
    edits: u64,
    /// Contenu choisi (`panneau.txt`) et scènes montrées.
    prefs: PanelPrefs,
    scenes: Vec<String>,
    /// Échec de la dernière action multimédia (aucun lecteur…).
    media_problem: Option<String>,
}

impl Panel {
    fn listen(&self, context: &ComponentContext<Self>) {
        let incoming = Arc::clone(&self.incoming);
        context.spawn_background(move |_| {
            let next = incoming
                .lock()
                .ok()
                .and_then(|rx| rx.recv().ok())
                .unwrap_or_else(|| Incoming::Error(tr("écoute du service arrêtée").into()));
            PanelMsg::Service(Arc::new(Mutex::new(Some(next))))
        });
    }

    fn view_model(&self) -> viewmodel::MainView {
        let name = self
            .snapshot
            .info
            .as_ref()
            .and_then(|i| i.name.clone())
            .or_else(|| self.snapshot.device_name.clone());
        let read_only = self
            .snapshot
            .read_only
            .as_ref()
            .map(|_| tr("lecture seule"));
        viewmodel::main_view(
            name.as_deref(),
            self.snapshot.state.as_ref(),
            &[],
            self.service_error.as_deref(),
            read_only,
        )
        .with_system_battery(self.snapshot.system_battery)
        .with_service_down(self.service_error.is_some())
    }

    fn send(&mut self, command: Command) {
        let sent = self.outbox.send(command);
        self.note_sent(sent);
    }

    fn note_sent(&mut self, sent: bool) {
        if sent {
            self.requests.sent();
            self.busy = true;
        }
    }
}

impl Component for Panel {
    type Input = ();
    type Message = PanelMsg;

    fn create(_input: &(), context: &ComponentContext<Self>) -> Self {
        let (listening, incoming, commands) = spawn_service(false);
        let panel = Self {
            snapshot: Snapshot::default(),
            service_error: None,
            busy: false,
            requests: Requests::default(),
            incoming,
            _listening: listening,
            outbox: Outbox::new(commands),
            edits: 0,
            prefs: PanelPrefs::default(),
            scenes: Vec::new(),
            media_problem: None,
        };
        let mut panel = panel;
        let all: Vec<String> = paths::load_scenes().0.into_iter().map(|s| s.name).collect();
        panel.prefs = paths::load_panel_prefs();
        panel.scenes = panel.prefs.shown_scenes(&all);
        panel.listen(context);
        context.spawn_background(|_| PanelMsg::Place(0));
        panel
    }

    fn update(&mut self, message: PanelMsg, context: &ComponentContext<Self>) {
        let controls = self.view_model().controls;
        match message {
            PanelMsg::Service(cell) => {
                let incoming = cell.lock().ok().and_then(|mut c| c.take());
                if let Some(failure) = incoming.as_ref().and_then(|i| self.requests.on_incoming(i))
                {
                    self.snapshot.problem = Some(failure);
                }
                self.busy = self.requests.busy();
                match incoming {
                    Some(Incoming::Snapshot(s)) => {
                        self.snapshot = s;
                        self.service_error = None;
                    }
                    Some(Incoming::Submitted(_) | Incoming::Rejected(_)) => {}
                    Some(Incoming::Event(e)) => {
                        self.snapshot.apply(&e);
                        self.service_error = None;
                    }
                    Some(Incoming::Error(reason)) => {
                        self.snapshot = Snapshot::default();
                        self.service_error = Some(reason);
                    }
                    // Seule la fenêtre principale lance le service.
                    Some(Incoming::Starting) => {}
                    None => {}
                }
                let writable = self.view_model().writable;
                self.outbox.sync(writable.then_some(self.snapshot.session));
                self.listen(context);
            }
            PanelMsg::Place(tries) => {
                if !desktop::place_panel() && tries < 50 {
                    context.spawn_background(move |_| {
                        std::thread::sleep(Duration::from_millis(50));
                        PanelMsg::Place(tries + 1)
                    });
                }
            }
            PanelMsg::NoiseMode(Some(i)) => {
                if i32::try_from(i).ok() != Some(controls.noise_mode) {
                    self.send(Command::SetMode(match i {
                        0 => NoiseModeRequest::Adaptive,
                        1 => NoiseModeRequest::Custom,
                        _ => NoiseModeRequest::Off,
                    }));
                }
            }
            PanelMsg::NoiseMode(None) => {}
            PanelMsg::Level(v) => {
                let level = v.round().clamp(0.0, 100.0) as u8;
                if i32::from(level) != controls.level || self.outbox.level.is_some() {
                    self.outbox.level = Some(level);
                    self.edits += 1;
                    let edit = self.edits;
                    context.spawn_background(move |_| {
                        std::thread::sleep(SETTLE);
                        PanelMsg::Settled(edit)
                    });
                }
            }
            PanelMsg::Settled(edit) => {
                if edit == self.edits {
                    let sent = self.outbox.settle();
                    self.note_sent(sent);
                }
            }
            PanelMsg::AntiWind(on) => {
                if controls.anti_wind != on && self.snapshot.state.is_some() {
                    self.send(Command::SetAntiWind(on));
                }
            }
            PanelMsg::Profile(on) => {
                let current = self
                    .snapshot
                    .state
                    .and_then(|s| hotkeys::profile_toggle(&s));
                // `profile_toggle` donne la valeur à envoyer : l'inverse de
                // l'état actuel.
                if current == Some(on) {
                    self.send(Command::SetSoundProfile(on));
                }
            }
            PanelMsg::Scene(name) => self.send(Command::ApplyScene(name)),
            PanelMsg::Media(action) => match media::prepare(action) {
                Ok(work) => {
                    context.spawn_background(move |_| PanelMsg::MediaDone(work().err()));
                }
                Err(reason) => self.media_problem = Some(reason),
            },
            PanelMsg::MediaDone(problem) => self.media_problem = problem,
            PanelMsg::OpenWindow => {
                desktop::show();
                desktop::close_panel();
            }
        }
    }

    fn view(&self, _input: &(), context: &mut ViewContext<Self>) -> View {
        context.window_title(desktop::PANEL_TITLE);
        let p = &self.prefs;
        let v = self.view_model();
        let c = &v.controls;
        let state = self.snapshot.state;
        let profile_on = state.is_some_and(|s| hotkeys::profile_toggle(&s) == Some(false));
        let profile_enabled =
            v.writable && state.is_some_and(|s| hotkeys::profile_toggle(&s).is_some());

        // Blocs et leur hauteur : la fenêtre n'a ni vide ni défilement.
        let mut blocks: Vec<(f64, View)> = vec![(HEADER, self.header(&v, context))];
        if p.noise || p.level {
            let mut rows: Vec<View> = Vec::new();
            let mut height = 2.0 * CARD_PADDING;
            if p.noise {
                rows.push(noise_modes(c.noise_mode, v.writable, context));
                height += ROW;
            }
            if p.level {
                rows.push(level(c.level, v.writable, context));
                height += LEVEL;
            }
            if rows.len() == 2 {
                height += GAP;
            }
            blocks.push((height, card(rows)));
        }
        let mut tiles = vec![tile(
            tr("Anti-vent"),
            "\u{E720}",
            c.anti_wind,
            v.writable,
            context.callback(|on: Option<bool>| PanelMsg::AntiWind(on.unwrap_or(false))),
        )];
        if p.profile {
            tiles.push(tile(
                tr("Profil personnalisé"),
                "\u{E77B}",
                profile_on,
                profile_enabled,
                context.callback(|on: Option<bool>| PanelMsg::Profile(on.unwrap_or(false))),
            ));
        }
        blocks.push((TILE, columns(tiles, 2, GAP)));
        if !self.scenes.is_empty() {
            let enabled = v.writable && !self.busy;
            let scenes: Vec<View> = self
                .scenes
                .iter()
                .map(|name| {
                    Button::new()
                        .is_enabled(enabled)
                        .horizontal_alignment(HorizontalAlignment::Stretch)
                        .height(ROW)
                        .automation_name(trf("Scène « {} »", &[name]))
                        .on_click(context.message(PanelMsg::Scene(name.clone())))
                        .content(one_line(name))
                        .tooltip(name.clone())
                })
                .collect();
            // Trois scènes tiennent sur une ligne ; une ou deux aussi.
            let per_row = if scenes.len() == 4 { 2 } else { scenes.len() };
            let rows = scenes.len().div_ceil(per_row) as f64;
            blocks.push((
                LABEL + rows * ROW + (rows - 1.0) * GAP,
                StackPanel::new()
                    .children((
                        TextBlock::new()
                            .text(tr("Scènes"))
                            .font_size(12.0)
                            .opacity(0.8)
                            .height(LABEL)
                            .automation_heading_level(AutomationHeadingLevel::Level2),
                        columns(scenes, per_row, GAP),
                    ))
                    .into(),
            ));
        }
        if p.media {
            blocks.push((ROW, self.media(context)));
        }
        let height = 2.0 * MARGIN
            + blocks.iter().map(|(h, _)| h).sum::<f64>()
            + GAP_BLOCKS * (blocks.len() - 1) as f64;
        context.window_visuals(
            WindowVisuals::new()
                .backdrop(SystemBackdrop::Acrylic)
                .theme(crate::app::window_theme(momentum_core::appearance::load()))
                .client_size(WIDTH, height),
        );
        StackPanel::new()
            .spacing(GAP_BLOCKS)
            .margin(MARGIN)
            .keyed_children(blocks.into_iter().enumerate().map(|(i, (height, view))| {
                KeyedView::new(
                    format!("element-{i}"),
                    Border::new().height(height).content(view),
                )
            }))
            .into()
    }
}

/// Dimensions, en pixels indépendants de l'échelle (grille de 4).
const WIDTH: f64 = 360.0;
const MARGIN: f64 = 16.0;
const GAP_BLOCKS: f64 = 12.0;
const GAP: f64 = 8.0;
const HEADER: f64 = 40.0;
const ROW: f64 = 36.0;
const TILE: f64 = 44.0;
const LEVEL: f64 = 52.0;
const LABEL: f64 = 22.0;
const CARD_PADDING: f64 = 12.0;

/// Texte sur une ligne, coupé par des points de suspension.
fn one_line(text: &str) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_size(13.0)
        .text_wrapping(TextWrapping::NoWrap)
        .text_trimming(TextTrimming::CharacterEllipsis)
}

/// Icône de Windows ; la bibliothèque la dessine en 20, sans autre taille.
fn icon(glyph: &str) -> FontIcon {
    FontIcon::new().glyph(glyph).width(20.0).height(20.0)
}

fn card(rows: Vec<View>) -> View {
    Border::new()
        .background(ThemeBrush::CardBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(8.0)
        .padding(CARD_PADDING - 1.0)
        .content(
            StackPanel::new().spacing(GAP).keyed_children(
                rows.into_iter()
                    .enumerate()
                    .map(|(i, v)| KeyedView::new(i as u64, v)),
            ),
        )
        .into()
}

/// Vues de même largeur, `per_row` par ligne.
fn columns(views: Vec<View>, per_row: usize, gap: f64) -> View {
    let per_row = per_row.min(views.len()).max(1);
    let rows = views.len().div_ceil(per_row);
    Grid::new()
        .columns(vec![GridLength::Star(1.0); per_row])
        .rows(vec![GridLength::Auto; rows])
        .column_spacing(gap)
        .row_spacing(gap)
        .keyed_children(views.into_iter().enumerate().map(|(i, view)| {
            KeyedView::new(
                i as u64,
                Border::new()
                    .grid_column((i % per_row) as i32)
                    .grid_row((i / per_row) as i32)
                    .content(view),
            )
        }))
        .into()
}

/// Tuile à bascule, comme dans les paramètres rapides de Windows.
fn tile(
    label: &str,
    glyph: &str,
    on: bool,
    enabled: bool,
    toggled: Callback<Option<bool>>,
) -> View {
    ToggleButton::new()
        .is_checked(on)
        .is_enabled(enabled)
        .on_is_checked_changed(toggled)
        .automation_name(label)
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .height(TILE)
        .content(
            StackPanel::new()
                .orientation(Orientation::Horizontal)
                .spacing(GAP)
                .children((icon(glyph), one_line(label))),
        )
        .into()
}

fn noise_modes(selected: i32, enabled: bool, context: &mut ViewContext<Panel>) -> View {
    let modes = viewmodel::NOISE_MODES.iter().enumerate().map(|(i, label)| {
        let current = selected == i as i32;
        Button::new()
            .style(if current {
                ButtonStyle::Accent
            } else {
                ButtonStyle::Subtle
            })
            .is_enabled(enabled)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .height(ROW)
            .automation_id(format!("panneau-mode-{i}"))
            .automation_name(if current {
                trf("{} (mode actuel)", &[&tr(label)])
            } else {
                tr(label).into()
            })
            .on_click(context.message(PanelMsg::NoiseMode(Some(i))))
            .content(one_line(tr(label)).font_size(12.0))
            .into()
    });
    columns(modes.collect(), 3, 2.0)
}

fn level(value: i32, enabled: bool, context: &mut ViewContext<Panel>) -> View {
    StackPanel::new()
        .children((
            Grid::new()
                .columns([GridLength::Star(1.0), GridLength::Auto])
                .height(20.0)
                .children((
                    one_line(tr("ANC / transparence")),
                    TextBlock::new()
                        .text(trf("{} %", &[&value]))
                        .font_size(13.0)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .grid_column(1),
                )),
            Slider::new()
                .minimum(0.0)
                .maximum(100.0)
                // Pas de 1 : une valeur lue ne peut pas être arrondie.
                .step_frequency(1.0)
                .value(f64::from(value))
                .is_enabled(enabled)
                .automation_name(tr("ANC ↔ transparence"))
                .on_value_changed(context.callback(PanelMsg::Level)),
        ))
        .into()
}

impl Panel {
    /// Nom du casque, état, batterie et accès à la fenêtre complète.
    fn header(&self, v: &viewmodel::MainView, context: &mut ViewContext<Self>) -> View {
        let status = if self.busy {
            tr("Envoi au casque…").to_string()
        } else if v.connected {
            trf("Batterie : {}", &[&v.battery_text])
        } else {
            v.connection.clone()
        };
        Grid::new()
            .columns([GridLength::Auto, GridLength::Star(1.0), GridLength::Auto])
            .column_spacing(12.0)
            .children((
                icon("\u{E7F6}").vertical_alignment(VerticalAlignment::Center),
                StackPanel::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children((
                        one_line(&v.title)
                            .font_size(15.0)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .automation_heading_level(AutomationHeadingLevel::Level1),
                        one_line(&status).font_size(12.0).opacity(0.8),
                    )),
                Border::new()
                    .grid_column(2)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(
                        Button::new()
                            .style(ButtonStyle::Subtle)
                            .automation_name(tr("Ouvrir Momentum 5 Control"))
                            .on_click(context.message(PanelMsg::OpenWindow))
                            .content(icon("\u{E8A7}"))
                            .tooltip(tr("Ouvrir Momentum 5 Control")),
                    ),
            ))
            .into()
    }

    /// Lecteurs du PC : trois boutons au centre, ou la raison d'un échec.
    fn media(&self, context: &mut ViewContext<Self>) -> View {
        let button = |action: MediaAction, glyph: &str| -> View {
            Button::new()
                .style(ButtonStyle::Subtle)
                .width(48.0)
                .height(ROW)
                .automation_name(action.label())
                .on_click(context.message(PanelMsg::Media(action)))
                .content(icon(glyph))
                .tooltip(action.label())
        };
        let buttons = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(GAP)
            .children((
                button(MediaAction::Previous, "\u{E892}"),
                button(MediaAction::PlayPause, "\u{E768}"),
                button(MediaAction::Next, "\u{E893}"),
            ));
        let problem = self.media_problem.as_deref();
        Grid::new()
            .columns([GridLength::Star(1.0), GridLength::Auto])
            .column_spacing(GAP)
            .children((
                one_line(problem.unwrap_or(tr("Lecteurs du PC")))
                    .font_size(12.0)
                    .opacity(0.8)
                    .vertical_alignment(VerticalAlignment::Center),
                Border::new().grid_column(1).content(buttons),
            ))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Curseur mis à 80, `next`, puis fin du délai et fermeture : demandes
    /// envoyées au service.
    fn after_level(session: Option<u64>, next: impl FnOnce(&mut Outbox)) -> Vec<(Command, u64)> {
        let (tx, rx) = mpsc::channel();
        let mut outbox = Outbox::new(tx);
        outbox.sync(session);
        outbox.level = Some(80);
        next(&mut outbox);
        drop(outbox);
        rx.iter().collect()
    }

    #[test]
    fn a_mode_or_a_scene_replaces_the_waiting_level() {
        for command in [
            Command::SetMode(NoiseModeRequest::Adaptive),
            Command::ApplyScene("Essai".into()),
        ] {
            let sent = after_level(Some(3), |outbox| {
                assert!(outbox.send(command.clone()));
                outbox.settle();
            });
            assert_eq!(sent, [(command, 3)]);
        }
        // Un réglage sans rapport ne la remplace pas.
        let sent = after_level(Some(3), |outbox| {
            outbox.send(Command::SetAntiWind(true));
        });
        assert_eq!(sent.len(), 2);
    }

    #[test]
    fn closing_the_panel_sends_the_waiting_level_once() {
        let level = [(Command::SetLevel(80), 3)];
        assert_eq!(after_level(Some(3), |_| {}), level);
        assert_eq!(
            after_level(Some(3), |outbox| {
                outbox.settle();
            }),
            level
        );
        // Lecture seule ou casque absent.
        assert_eq!(after_level(None, |_| {}), []);
    }

    #[test]
    fn another_connection_cancels_the_waiting_level() {
        for next in [Some(4), None] {
            let sent = after_level(Some(3), |outbox| {
                outbox.sync(next);
                outbox.sync(Some(4));
            });
            assert_eq!(sent, []);
        }
        // Même connexion relue : la valeur reste.
        assert_eq!(after_level(Some(3), |o| o.sync(Some(3))).len(), 1);
    }
}
