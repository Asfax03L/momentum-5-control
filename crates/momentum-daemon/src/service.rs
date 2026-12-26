//! Partie commune du service, quel que soit le transport : état courant,
//! traduction des commandes de l'API, boucle des événements du worker
//! (historique de la batterie, notifications).

use momentum_core::i18n::{tr, trf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use anyhow::Context;
use momentum_client::{Command, ConnectionInfo, Event, Snapshot};
use momentum_core::alerts::{Alert, AlertTracker, IdleTracker, NotificationPrefs};
use momentum_core::battery_log::BatteryLog;
use momentum_core::device::Connection;
use momentum_core::journal::{self, Journal, NoiseKind};
use momentum_core::request::Outcome;
use momentum_core::{paths, scenes};
use momentum_service::worker::{self, Job, WorkerCommand, WorkerEvent};

/// État partagé entre le transport et la boucle des événements.
#[derive(Default)]
pub struct Shared {
    pub snapshot: Snapshot,
    /// Appareils appairés avec leur adresse (jamais envoyée aux interfaces).
    pub devices: Vec<Connection>,
    /// Historique de la batterie, écrit dans `battery_file` à chaque mesure.
    pub battery_log: BatteryLog,
    /// `batterie.csv` du service (`paths::battery_file`), fixé au démarrage ;
    /// `None` : rien n'est écrit (essais, qui ne touchent jamais aux données
    /// de l'utilisateur, A01 de l'audit du 24/10/2026).
    pub battery_file: Option<std::path::PathBuf>,
    /// Dernier numéro de demande attribué.
    pub last_id: u64,
    /// Une seule action système à la fois, indépendante de la session GAIA.
    pub reconnecting: Arc<AtomicBool>,
    /// Entrée des événements du worker : le service y publie le résultat
    /// des demandes qu'il traite lui-même.
    pub events: Option<Sender<WorkerEvent>>,
    /// Demandes venues de la recherche du bureau (KRunner) : sans fenêtre
    /// pour l'afficher, un échec est montré en notification.
    pub runner_requests: Vec<u64>,
    /// Journal des événements, écrit dans `journal_file` (même règle que
    /// `battery_file` : `None` dans les essais).
    pub journal: Journal,
    pub journal_file: Option<std::path::PathBuf>,
    /// Entrée du worker, pour les scènes automatiques.
    pub commands: Option<Sender<Job>>,
    /// Scènes lancées automatiquement, en attente de leur compte rendu.
    pub auto_scenes: Vec<u64>,
    /// Scène « à la connexion » à lancer dès le premier état lu.
    pub connection_scene_pending: bool,
}

/// Reçoit une demande d'une interface : numéro attribué, puis la demande
/// part au worker (ou est faite ici). Son résultat arrive en `Event::Done`
/// avec ce numéro. `Err` : refusée tout de suite, sans numéro ni envoi.
/// `session` : connexion vue par l'interface (0 : la connexion courante).
pub fn submit(
    command: Command,
    session: u64,
    shared: &mut Shared,
    commands: &Sender<Job>,
) -> Result<u64, String> {
    if command != Command::ReconnectHeadset && session != 0 && session != shared.snapshot.session {
        return Err(tr("demande faite pour une connexion précédente : état à relire").to_string());
    }
    if command == Command::ReconnectHeadset {
        return submit_reconnect(
            shared,
            paths::load_headset_fingerprint(),
            momentum_service::reconnect::request,
        );
    }
    let worker_command = handle(command, shared)?;
    shared.last_id += 1;
    let id = shared.last_id;
    match worker_command {
        Some(command) => {
            commands
                .send(Job {
                    id,
                    // Le zéro public désigne la connexion courante à l'admission.
                    session: shared.snapshot.session,
                    command,
                })
                .map_err(|_| tr("le worker s'est arrêté").to_string())?;
            // Casque lu et inscriptible : `problem` ne peut être qu'un ancien
            // refus. Comme dans les interfaces, la demande suivante le remplace.
            shared.snapshot.problem = None;
        }
        None => {
            if let Some(events) = &shared.events {
                let _ = events.send(WorkerEvent::Done {
                    id,
                    outcome: Outcome::Applied,
                    details: None,
                });
            }
        }
    }
    Ok(id)
}

/// Action injectée pour les essais ; aucun envoi au worker GAIA.
fn submit_reconnect(
    shared: &mut Shared,
    remembered: Option<String>,
    action: impl FnOnce(Option<&str>) -> Outcome + Send + 'static,
) -> Result<u64, String> {
    let events = shared.events.clone().ok_or(tr("service pas encore prêt"))?;
    let busy = Arc::clone(&shared.reconnecting);
    if busy.swap(true, Ordering::AcqRel) {
        return Err(tr("une reconnexion est déjà en cours").into());
    }
    shared.last_id += 1;
    let id = shared.last_id;
    let spawned = std::thread::Builder::new()
        .name("reconnexion-systeme".into())
        .spawn(move || {
            let outcome = action(remembered.as_deref());
            busy.store(false, Ordering::Release);
            let _ = events.send(WorkerEvent::Done {
                id,
                outcome,
                details: None,
            });
        });
    if spawned.is_err() {
        shared.reconnecting.store(false, Ordering::Release);
        return Err(tr("impossible de lancer la demande système").into());
    }
    Ok(id)
}

/// Traite une commande de l'API : `Some` pour le worker (casque), `None`
/// si le service l'a faite lui-même ; `Err` : refusée (raison).
pub fn handle(command: Command, shared: &mut Shared) -> Result<Option<WorkerCommand>, String> {
    if command == Command::ClearJournal {
        let mut empty = shared.journal.clone();
        empty.clear();
        store_journal(&empty, shared.journal_file.as_deref())
            .map_err(|e| trf("journal non effacé : écriture impossible ({})", &[&e]))?;
        shared.journal = empty;
        tracing::info!("journal des événements effacé");
        return Ok(None);
    }
    if command == Command::ClearBatteryHistory {
        // Effacé seulement une fois l'historique vide enregistré : un échec
        // d'écriture est un refus, pas un faux succès (A04).
        let mut empty = shared.battery_log.clone();
        empty.clear();
        store_battery_log(&empty, shared.battery_file.as_deref())
            .map_err(|e| trf("historique non effacé : écriture impossible ({})", &[&e]))?;
        shared.battery_log = empty;
        tracing::info!("historique de la batterie effacé");
        return Ok(None);
    }
    to_worker(command, shared).map(Some)
}

/// Traduit une commande du casque en commande du worker ; `Err` : refusée
/// par le service (raison).
fn to_worker(command: Command, shared: &Shared) -> Result<WorkerCommand, String> {
    let writable = shared.snapshot.state.is_some() && shared.snapshot.read_only.is_none();
    if !writable {
        return Err(tr("casque absent ou en lecture seule").to_string());
    }
    Ok(match command {
        Command::SetMode(m) => WorkerCommand::SetMode(m),
        Command::SetLevel(l) => WorkerCommand::SetLevel(l.min(100)),
        Command::SetAntiWind(on) => WorkerCommand::SetAntiWind(on),
        Command::SetSpatial(on) => WorkerCommand::SetSpatial(on),
        Command::SetHeadTracking(on) => WorkerCommand::SetHeadTracking(on),
        Command::SetMultipoint(on) => WorkerCommand::SetMultipoint(on),
        Command::SetEqBand(band, gain) => WorkerCommand::SetEqBand(band, gain),
        Command::SetEqFlat => WorkerCommand::SetEqFlat,
        Command::SetEqGains(gains) => WorkerCommand::SetEqGains(gains),
        Command::SetBassBoost(on) => WorkerCommand::SetBassBoost(on),
        Command::SetSpeechClarity(on) => WorkerCommand::SetSpeechClarity(on),
        Command::SetSoundProfile(on) => WorkerCommand::SetSoundProfile(on),
        Command::SetTouchControls(on) => WorkerCommand::SetTouchControls(on),
        Command::SetBatteryProtection(on) => WorkerCommand::SetBatteryProtection(on),
        Command::SetSmartPause(on) => WorkerCommand::SetSmartPause(on),
        Command::SetAutoAnswer(on) => WorkerCommand::SetAutoAnswer(on),
        Command::SetComfortCall(on) => WorkerCommand::SetComfortCall(on),
        Command::SetTransparencyPause(on) => WorkerCommand::SetTransparencyPause(on),
        Command::SetSidetone(level) => WorkerCommand::SetSidetone(level),
        Command::SetAutoOff(s) => WorkerCommand::SetAutoOff(s),
        Command::SetPromptMode(m) => WorkerCommand::SetPromptMode(m),
        Command::SetPromptVolume(v) => WorkerCommand::SetPromptVolume(v),
        Command::SetName(n) => WorkerCommand::SetName(n),
        Command::ToggleConnection {
            index,
            name,
            connect,
            device,
        } => {
            // L'appareil désigné par son identifiant opaque (F05 de la
            // revue) ; une interface ancienne donne la position et le nom,
            // acceptés seulement si ce nom est unique dans la liste. Le worker
            // le retrouve ensuite par son adresse.
            let found = match &device {
                Some(id) => shared.devices.iter().find(|d| &d.opaque_id() == id),
                None => {
                    if shared.devices.iter().filter(|d| d.name == name).count() > 1 {
                        return Err(trf(
                            "plusieurs appareils s'appellent « {} » : interface à mettre à jour",
                            &[&name],
                        ));
                    }
                    shared.devices.get(index).filter(|d| d.name == name)
                }
            };
            let device = found.cloned().ok_or_else(|| {
                trf(
                    "appareil « {} » introuvable dans la liste (liste changée ?)",
                    &[&name],
                )
            })?;
            WorkerCommand::ToggleConnection { device, connect }
        }
        Command::ApplyScene(name) => {
            let (list, _) = paths::load_scenes();
            let scene = scenes::find(&list, &name)
                .cloned()
                .ok_or_else(|| trf("scène « {} » introuvable dans le fichier", &[&name]))?;
            WorkerCommand::ApplyScene {
                scene,
                presets: paths::scene_presets(),
                reply: None,
            }
        }
        Command::ExportProfile(path) => WorkerCommand::ExportProfile(path),
        Command::ReconnectHeadset => unreachable!("traitée par `submit`"),
        Command::ClearBatteryHistory | Command::ClearJournal => {
            unreachable!("traitée par `handle`")
        }
    })
}

/// Événement du worker → événement de l'API (les adresses restent ici).
fn to_api(event: WorkerEvent, shared: &mut Shared) -> Event {
    match event {
        WorkerEvent::Searching => Event::Searching,
        WorkerEvent::NotFound(reason) => Event::NotFound(reason),
        WorkerEvent::SystemBattery(percent) => Event::SystemBattery(percent),
        WorkerEvent::Connected {
            name,
            headset_id,
            read_only,
            session,
        } => Event::Connected {
            name,
            headset_id: Some(headset_id),
            read_only,
            session,
        },
        WorkerEvent::State(s) | WorkerEvent::Unchanged(s) => Event::State(s),
        WorkerEvent::Equalizer(eq) => Event::Equalizer(eq),
        WorkerEvent::Connections(devices) => {
            let list = devices
                .iter()
                .map(|d| ConnectionInfo {
                    id: d.opaque_id(),
                    name: d.name.clone(),
                    connected: d.connected,
                    this_device: d.this_device,
                    state: d.state,
                })
                .collect();
            shared.devices = devices;
            Event::Connections(list)
        }
        WorkerEvent::Info(info) => Event::Info(info),
        WorkerEvent::Exported(r) => Event::Exported(r),
        WorkerEvent::Lost(reason) => Event::Lost(reason),
        WorkerEvent::Refused(reason) => Event::Refused(reason),
        WorkerEvent::SceneApplied(_, report, outcome) => {
            Event::SceneApplied(report.for_display(&outcome))
        }
        WorkerEvent::Done {
            id,
            outcome,
            details,
        } => Event::Done {
            id,
            outcome,
            details,
        },
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn load_battery_log(path: Option<&std::path::Path>) -> BatteryLog {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .map(|text| BatteryLog::parse(&text, unix_now()))
        .unwrap_or_default()
}

/// Écrit l'historique (remplacement d'un bloc, sous le verrou du dossier) ;
/// sans fichier (`None`), rien n'est écrit.
fn store_battery_log(log: &BatteryLog, path: Option<&std::path::Path>) -> std::io::Result<()> {
    match path {
        Some(path) => paths::write_user_file(path, &log.to_text()),
        None => Ok(()),
    }
}

/// Enregistrement d'une mesure : un échec est journalisé, la mesure reste
/// en mémoire et repart à l'écriture suivante.
fn record_battery_log(shared: &Shared) {
    if let Err(e) = store_battery_log(&shared.battery_log, shared.battery_file.as_deref()) {
        tracing::warn!(%e, "enregistrement de l'historique de la batterie");
    }
}

fn toast(alert: Option<Alert>, enabled: impl FnOnce(&NotificationPrefs) -> bool) {
    // Préférences relues à chaque avis : un changement dans les interfaces
    // compte sans redémarrer le service.
    if let Some(a) = alert
        && enabled(&NotificationPrefs::load())
    {
        momentum_service::desktop::show_toast(&a.title, &a.body);
    }
}

fn load_journal(path: Option<&std::path::Path>) -> Journal {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .map(|text| Journal::parse(&text, unix_now()))
        .unwrap_or_default()
}

fn store_journal(journal: &Journal, path: Option<&std::path::Path>) -> std::io::Result<()> {
    match path {
        Some(p) => paths::write_user_file(p, &journal.to_text()),
        None => Ok(()),
    }
}

/// Note un événement au journal et l'écrit.
fn note(shared: &mut Shared, event: journal::Event) {
    if shared.journal.record(unix_now(), event)
        && let Err(e) = store_journal(&shared.journal, shared.journal_file.as_deref())
    {
        tracing::warn!(%e, "enregistrement du journal des événements");
    }
}

/// Lance une scène automatique (casque inscriptible) ; son compte rendu
/// sera noté « automatique » au journal.
fn apply_automatic(shared: &mut Shared, name: &str) {
    let Some(commands) = shared.commands.clone() else {
        return;
    };
    match submit(Command::ApplyScene(name.to_string()), 0, shared, &commands) {
        Ok(id) => {
            tracing::info!("scène automatique lancée");
            shared.auto_scenes.push(id);
        }
        Err(reason) => {
            tracing::warn!(%reason, "scène automatique refusée");
            note(shared, journal::Event::Refused(reason));
        }
    }
}

/// Seules les règles configurées et leurs correspondances survivent au relevé.
#[derive(Default)]
struct Presence {
    rules: Vec<String>,
    previous: Option<Vec<String>>,
}

impl Presence {
    fn observe(
        &mut self,
        rules: Vec<String>,
        key: fn(&str) -> String,
        read: impl FnOnce() -> momentum_service::presence::Observation,
    ) -> Option<(Vec<String>, Vec<String>)> {
        if self.rules != rules {
            self.rules = rules;
            self.previous = None;
        }
        if self.rules.is_empty() {
            return None;
        }
        let observed = read().ok()?;
        let now: Vec<_> = observed
            .iter()
            .map(|name| key(name))
            .filter(|name| self.rules.contains(name))
            .collect();
        let before = self.previous.replace(now.clone())?;
        Some((before, now))
    }
}

/// Scènes automatiques, vérifiées toutes les 20 s : à heure fixe (une fois
/// par jour), au lancement d'un programme et à la connexion du PC à un
/// réseau ; toutes les minutes en arrivant à un lieu. Seulement si le casque
/// est connecté et inscriptible. Programmes, réseaux et position ne sont lus
/// que si une scène les utilise, et jamais journalisés.
pub fn spawn_scheduler(shared: Arc<Mutex<Shared>>) -> anyhow::Result<()> {
    use momentum_core::scenes::Trigger;
    use momentum_service::presence;
    std::thread::Builder::new()
        .name("scenes-automatiques".into())
        .spawn(move || {
            let mut last: Option<(u32, u8, u8)> = None;
            let mut programs = Presence::default();
            let mut networks = Presence::default();
            let mut arrivals = momentum_core::place::Arrivals::default();
            let mut turn = 0u8;
            loop {
                std::thread::sleep(std::time::Duration::from_secs(20));
                let (scene_list, _) = paths::load_scenes();
                let mut due: Vec<String> = Vec::new();
                if let Some(now) = momentum_service::clock::local_minute()
                    && last != Some(now)
                {
                    last = Some(now);
                    due.extend(scenes::scene_at(&scene_list, now.1, now.2).map(|s| s.name.clone()));
                }
                let apps = scene_list
                    .iter()
                    .filter_map(|s| match &s.auto {
                        Some(Trigger::App(name)) => Some(scenes::program_key(name)),
                        _ => None,
                    })
                    .collect();
                if let Some((before, now)) =
                    programs.observe(apps, scenes::program_key, presence::running_programs)
                {
                    due.extend(
                        scenes::scenes_for_new_programs(&scene_list, &before, &now)
                            .into_iter()
                            .map(|s| s.name.clone()),
                    );
                }
                let rules = scene_list
                    .iter()
                    .filter_map(|s| match &s.auto {
                        Some(Trigger::Network(name)) => Some(name.clone()),
                        _ => None,
                    })
                    .collect();
                if let Some((before, now)) =
                    networks.observe(rules, str::to_owned, presence::network_names)
                {
                    due.extend(
                        scenes::scenes_for_new_networks(&scene_list, &before, &now)
                            .into_iter()
                            .map(|s| s.name.clone()),
                    );
                }
                let places: Vec<_> = scene_list
                    .iter()
                    .filter_map(|s| match &s.auto {
                        Some(Trigger::Place(place)) => Some(*place),
                        _ => None,
                    })
                    .collect();
                turn = (turn + 1) % 3;
                if !places.is_empty()
                    && turn == 0
                    && let Some(position) = presence::position()
                {
                    let arrived = arrivals.observe(&places, &position);
                    due.extend(
                        scene_list
                            .iter()
                            .filter(|s| {
                                matches!(&s.auto, Some(Trigger::Place(p)) if arrived.contains(p))
                            })
                            .map(|s| s.name.clone()),
                    );
                }
                if due.is_empty() {
                    continue;
                }
                if let Ok(mut sh) = shared.lock()
                    && sh.snapshot.state.is_some()
                    && sh.snapshot.read_only.is_none()
                {
                    for name in due {
                        apply_automatic(&mut sh, &name);
                    }
                }
            }
        })
        .context("lancement du thread des scènes automatiques")?;
    Ok(())
}

/// Lance le worker (seul propriétaire de la connexion) ; ses événements
/// arrivent sur le récepteur rendu, avec les résultats publiés par le
/// service lui-même (`Shared::events`).
pub fn spawn_worker(
    commands: Receiver<Job>,
    shared: &Mutex<Shared>,
) -> anyhow::Result<Receiver<WorkerEvent>> {
    let (events_tx, events_rx) = mpsc::channel::<WorkerEvent>();
    if let Ok(mut s) = shared.lock() {
        s.events = Some(events_tx.clone());
    }
    std::thread::Builder::new()
        .name("casque".into())
        .spawn(move || {
            worker::run(commands, |event| {
                let _ = events_tx.send(event);
            });
        })
        .context("lancement du thread casque")?;
    Ok(events_rx)
}

/// Boucle des événements du worker : historique de la batterie,
/// notifications, état partagé, puis `publish` pour le transport. Revient
/// quand le worker s'arrête.
pub fn pump(events: Receiver<WorkerEvent>, shared: &Mutex<Shared>, publish: impl FnMut(&Event)) {
    pump_with(events, shared, publish, unix_now, toast);
}

fn pump_with(
    events: Receiver<WorkerEvent>,
    shared: &Mutex<Shared>,
    mut publish: impl FnMut(&Event),
    mut clock: impl FnMut() -> u64,
    mut notify: impl FnMut(Option<Alert>, fn(&NotificationPrefs) -> bool),
) {
    if let Ok(mut s) = shared.lock() {
        s.battery_log = load_battery_log(s.battery_file.as_deref());
        s.journal = load_journal(s.journal_file.as_deref());
    }
    let mut alerts = AlertTracker::new();
    let mut idle = IdleTracker::default();
    for event in events {
        let now = clock();
        match &event {
            WorkerEvent::Connected { name, .. } => {
                // Le nom du casque peut être personnel : pas dans le journal.
                tracing::info!("casque connecté");
                notify(alerts.on_connected(name), |p| p.connection);
                if let Ok(mut sh) = shared.lock() {
                    note(&mut sh, journal::Event::Connected);
                    sh.connection_scene_pending = true;
                }
            }
            WorkerEvent::State(s) | WorkerEvent::Unchanged(s) => {
                notify(alerts.on_battery(s.battery), |p| p.low_battery);
                let charging = s.charge_state.map(|c| c.primary_status)
                    == Some(momentum_core::device::ChargerStatus::Charging);
                notify(alerts.on_charge(s.battery, charging), |p| p.full);
                notify(idle.on_codec(now, s.codec), |p| p.idle);
                if let Ok(mut sh) = shared.lock() {
                    if sh.battery_log.record(now, s.battery) {
                        record_battery_log(&sh);
                    }
                    note(
                        &mut sh,
                        journal::Event::Noise(NoiseKind::from_mode(s.noise.mode())),
                    );
                }
            }
            WorkerEvent::Lost(reason) => {
                tracing::warn!(%reason, "connexion perdue");
                notify(alerts.on_lost(), |p| p.connection);
                idle.reset();
                if let Ok(mut sh) = shared.lock() {
                    if sh.battery_log.interrupt(now) {
                        record_battery_log(&sh);
                    }
                    note(&mut sh, journal::Event::Lost);
                    sh.connection_scene_pending = false;
                }
            }
            WorkerEvent::Refused(reason) => {
                tracing::warn!(%reason, "réglage refusé");
                if let Ok(mut sh) = shared.lock() {
                    note(&mut sh, journal::Event::Refused(reason.clone()));
                }
            }
            WorkerEvent::SceneApplied(id, report, outcome) => {
                if let Ok(mut sh) = shared.lock() {
                    let automatic = sh.auto_scenes.contains(id);
                    sh.auto_scenes.retain(|other| other != id);
                    let name = report.scene.clone();
                    let confirmed = matches!(outcome, Outcome::Applied);
                    let entry = if matches!(outcome, Outcome::Unknown(_))
                        || (!confirmed && report.is_complete())
                    {
                        journal::Event::UnconfirmedScene { name, automatic }
                    } else {
                        journal::Event::Scene {
                            name,
                            automatic,
                            complete: confirmed,
                        }
                    };
                    note(&mut sh, entry);
                    if automatic && !confirmed {
                        drop(sh);
                        notify(
                            Some(Alert {
                                title: tr("Scène automatique incomplète").to_string(),
                                body: report.for_display(outcome).summary(),
                            }),
                            |_| true,
                        );
                    }
                }
            }
            WorkerEvent::Done { id, outcome, .. } => {
                let from_runner = shared.lock().is_ok_and(|mut sh| {
                    sh.auto_scenes.retain(|other| other != id);
                    let found = sh.runner_requests.contains(id);
                    sh.runner_requests.retain(|r| r != id);
                    found
                });
                if from_runner && !outcome.is_success() {
                    momentum_service::desktop::show_toast(
                        "Momentum 5 Control",
                        &outcome.describe_localized(),
                    );
                }
            }
            _ => {}
        }
        if matches!(event, WorkerEvent::Unchanged(_)) {
            continue;
        }
        let api_event = {
            let Ok(mut s) = shared.lock() else { break };
            let api_event = to_api(event, &mut s);
            s.snapshot.apply(&api_event);
            // Scène « à la connexion » : une fois le premier état enregistré
            // (sinon le service la refuserait), et seulement si le casque
            // accepte les réglages.
            if matches!(api_event, Event::State(_))
                && std::mem::take(&mut s.connection_scene_pending)
                && s.snapshot.read_only.is_none()
            {
                let (scene_list, _) = paths::load_scenes();
                if let Some(scene) = scenes::scene_on_connection(&scene_list) {
                    let name = scene.name.clone();
                    apply_automatic(&mut s, &name);
                }
            }
            api_event
        };
        publish(&api_event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use momentum_core::device::{HeadsetState, NoiseModeRequest};

    #[test]
    fn audit_automatic_scene_matches_id_and_clears_cancelled() {
        let (tx, rx) = mpsc::channel();
        let shared = Mutex::new(Shared {
            auto_scenes: vec![7, 9],
            ..Default::default()
        });
        for id in [8, 7, 9] {
            let outcome = if id == 9 {
                Outcome::Cancelled("test".into())
            } else {
                tx.send(WorkerEvent::SceneApplied(
                    id,
                    momentum_core::scenes::SceneReport {
                        scene: "Test".into(),
                        applied: vec![],
                        failed: None,
                        skipped: vec![],
                    },
                    Outcome::Applied,
                ))
                .unwrap();
                Outcome::Applied
            };
            tx.send(WorkerEvent::Done {
                id,
                outcome,
                details: None,
            })
            .unwrap();
        }
        drop(tx);
        pump(rx, &shared, |_| {});
        let sh = shared.lock().unwrap();
        assert!(sh.auto_scenes.is_empty());
        let origins: Vec<_> = sh
            .journal
            .entries()
            .iter()
            .filter_map(|entry| match entry.event {
                journal::Event::Scene { automatic, .. } => Some(automatic),
                _ => None,
            })
            .collect();
        assert_eq!(origins, [false, true]);
    }

    #[test]
    fn audit_stable_refresh_samples_and_idle() {
        let mut idle = IdleTracker::default();
        let mut log = BatteryLog::default();
        let mut alerts = Vec::new();
        for minute in 0..=31 {
            log.record(minute * 60, 80);
            if idle.on_codec(minute * 60, Some(0xff)).is_some() {
                alerts.push(minute);
            }
        }
        assert_eq!(alerts, [30]);
        assert_eq!(log.segments(0)[0], [(0, 80), (900, 80), (1800, 80)]);
        let (tx, rx) = mpsc::channel();
        tx.send(WorkerEvent::Unchanged(HeadsetState {
            battery: 80,
            ..Default::default()
        }))
        .unwrap();
        drop(tx);
        let shared = Mutex::new(Shared::default());
        pump(rx, &shared, |_| panic!("signal public redondant"));
        assert_eq!(shared.lock().unwrap().battery_log.segments(0)[0].len(), 1);
    }

    #[test]
    fn first_observation_is_only_a_reference() {
        use momentum_service::presence::ObservationError;
        for (key, name) in [
            (scenes::program_key as fn(&str) -> String, "Test.EXE"),
            (str::to_owned, "Test"),
        ] {
            let rule = key(name);
            let mut source = Presence::default();
            let rules = || vec![rule.clone()];
            let read = || Ok(vec!["Hors règle".into(), name.into()]);
            assert_eq!(source.observe(rules(), key, read), None);
            assert_eq!(source.previous, Some(rules()));
            for error in [ObservationError::Unavailable, ObservationError::Partial] {
                assert_eq!(source.observe(rules(), key, || Err(error)), None);
                assert_eq!(source.observe(rules(), key, read), Some((rules(), rules())));
            }
            assert_eq!(
                source.observe(rules(), key, || Ok(vec![])),
                Some((rules(), vec![]))
            );
            assert_eq!(source.observe(rules(), key, read), Some((vec![], rules())));
            assert_eq!(source.observe(vec!["Autre".into()], key, read), None);
            assert_eq!(source.observe(vec![], key, || unreachable!()), None);
            assert_eq!(source.previous, None);
        }
    }

    #[test]
    fn automatic_failure_warns_once_and_clears_the_request() {
        let shared = Mutex::new(Shared {
            auto_scenes: vec![7],
            ..Default::default()
        });
        let (tx, rx) = mpsc::channel();
        let report = momentum_core::scenes::SceneReport {
            scene: "Test".into(),
            applied: vec![],
            failed: None,
            skipped: vec![],
        };
        for id in [8, 7] {
            let outcome = Outcome::Unknown("perte simulée".into());
            tx.send(WorkerEvent::SceneApplied(
                id,
                report.clone(),
                outcome.clone(),
            ))
            .unwrap();
            tx.send(WorkerEvent::Done {
                id,
                outcome,
                details: None,
            })
            .unwrap();
        }
        drop(tx);
        let mut count = 0;
        pump_with(
            rx,
            &shared,
            |_| {},
            || 1,
            |a, _| count += usize::from(a.is_some()),
        );
        assert_eq!(count, 1);
        assert!(shared.lock().unwrap().auto_scenes.is_empty());
    }

    #[test]
    fn idle_notification_respects_preferences_and_starts_over_after_loss() {
        for enabled in [false, true] {
            let prefs = NotificationPrefs {
                idle: enabled,
                connection: false,
                low_battery: false,
                full: false,
            };
            let (tx, rx) = mpsc::channel();
            let shared = Mutex::new(Shared::default());
            let state = HeadsetState {
                battery: 80,
                codec: Some(0xff),
                ..Default::default()
            };
            for minute in 0..=60 {
                let event = if minute == 20 {
                    WorkerEvent::Lost("lecture impossible".into())
                } else {
                    WorkerEvent::Unchanged(state)
                };
                tx.send(event).unwrap();
            }
            drop(tx);
            let mut minute = 0;
            let mut count = 0;
            pump_with(
                rx,
                &shared,
                |_| {},
                || {
                    minute += 1;
                    minute * 60
                },
                |alert, accept| count += usize::from(alert.is_some() && accept(&prefs)),
            );
            assert_eq!(count, usize::from(enabled));
            let segments = shared.lock().unwrap().battery_log.segments(0);
            assert_eq!(segments.len(), 2);
            assert_eq!(segments[1][0].0, 22 * 60);
        }
    }

    fn connected() -> Shared {
        let mut s = Shared::default();
        s.snapshot.device_name = Some("MOMENTUM 5".into());
        s.snapshot.state = Some(HeadsetState::default());
        s
    }

    #[test]
    fn reconnect_is_tracked_without_gaia_and_refuses_concurrent_requests() {
        let (events, received) = mpsc::channel();
        let (started, ready) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let mut shared = Shared {
            events: Some(events),
            ..Shared::default()
        };
        let id = submit_reconnect(&mut shared, Some("fictif".into()), move |remembered| {
            assert_eq!(remembered, Some("fictif"));
            started.send(()).unwrap();
            blocked.recv().unwrap();
            Outcome::SystemRequested("demande système simulée".into())
        })
        .unwrap();
        ready
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        assert!(submit_reconnect(&mut shared, None, |_| panic!("pas de second appel")).is_err());
        release.send(()).unwrap();
        assert!(
            matches!(received.recv_timeout(std::time::Duration::from_secs(2)), Ok(WorkerEvent::Done { id: done, outcome: Outcome::SystemRequested(_), .. }) if done == id)
        );
        assert!(received.try_recv().is_err());
        assert!(!shared.reconnecting.load(Ordering::Acquire));
        // Sans mémorisation : vrai chemin de refus, sans aucune API système.
        let id = submit_reconnect(&mut shared, None, momentum_service::reconnect::request).unwrap();
        assert!(
            matches!(received.recv_timeout(std::time::Duration::from_secs(2)), Ok(WorkerEvent::Done { id: done, outcome: Outcome::Refused(reason), .. }) if done == id && reason.contains("aucun casque mémorisé"))
        );
        assert!(handle(Command::SetAntiWind(true), &mut shared).is_err());
    }

    /// Dossier d'essai propre au test (jamais celui de l'utilisateur).
    fn test_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "momentum-daemon-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn battery_history_is_cleared_without_the_headset() {
        let dir = test_dir("effacement");
        let file = dir.join("batterie.csv");
        let mut shared = Shared {
            battery_file: Some(file.clone()),
            ..Shared::default()
        };
        shared.battery_log.record(1_000, 80);
        shared.battery_log.record(2_000, 79);
        assert!(!shared.battery_log.entries().is_empty());
        // Casque absent : la commande est quand même faite, sans le worker.
        assert!(matches!(
            handle(Command::ClearBatteryHistory, &mut shared),
            Ok(None)
        ));
        assert!(shared.battery_log.entries().is_empty());
        let written = std::fs::read_to_string(&file).unwrap();
        assert!(BatteryLog::parse(&written, 3_000).entries().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_clear_is_refused_and_keeps_the_history() {
        // A04 : destination impossible à écrire (un dossier porte son nom).
        let dir = test_dir("effacement-echec");
        let file = dir.join("batterie.csv");
        std::fs::create_dir_all(&file).unwrap();
        let (commands, _received) = mpsc::channel();
        let (events, published) = mpsc::channel();
        let mut shared = Shared {
            battery_file: Some(file.clone()),
            events: Some(events),
            ..Shared::default()
        };
        shared.battery_log.record(1_000, 80);
        let refused = submit(Command::ClearBatteryHistory, 0, &mut shared, &commands);
        assert!(refused.unwrap_err().contains("historique non effacé"));
        assert!(published.try_recv().is_err());
        assert_eq!(shared.battery_log.entries().len(), 1);
        assert!(file.is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn commands_need_a_writable_headset() {
        let absent = Shared::default();
        assert!(to_worker(Command::SetAntiWind(true), &absent).is_err());
        let mut read_only = connected();
        read_only.snapshot.read_only = Some("autre modèle".into());
        assert!(to_worker(Command::SetAntiWind(true), &read_only).is_err());
        assert!(matches!(
            to_worker(Command::SetMode(NoiseModeRequest::Off), &connected()),
            Ok(WorkerCommand::SetMode(NoiseModeRequest::Off))
        ));
    }

    #[test]
    fn connection_toggle_checks_the_name_at_that_position() {
        let mut s = connected();
        s.devices = vec![Connection::synthetic(1, "Téléphone", true)];
        assert!(
            to_worker(
                Command::ToggleConnection {
                    index: 0,
                    name: "Tablette".into(),
                    connect: false,
                    device: None,
                },
                &s
            )
            .is_err()
        );
        assert!(
            to_worker(
                Command::ToggleConnection {
                    index: 0,
                    name: "Téléphone".into(),
                    connect: false,
                    device: None,
                },
                &s
            )
            .is_ok()
        );
    }

    #[test]
    fn level_is_capped_at_100() {
        assert!(matches!(
            to_worker(Command::SetLevel(250), &connected()),
            Ok(WorkerCommand::SetLevel(100))
        ));
    }

    #[test]
    fn requests_get_a_number_and_stale_sessions_are_refused() {
        let (commands, received) = mpsc::channel();
        let mut shared = connected();
        shared.snapshot.session = 7;
        let first = submit(Command::SetAntiWind(true), 7, &mut shared, &commands).unwrap();
        let second = submit(Command::SetAntiWind(false), 0, &mut shared, &commands).unwrap();
        shared.snapshot.session = 8;
        assert!(second > first);
        let job = received.try_recv().unwrap();
        assert_eq!((job.id, job.session), (first, 7));
        // Demande faite pour la connexion 1 : refusée sans numéro ni envoi.
        assert!(submit(Command::SetAntiWind(true), 1, &mut shared, &commands).is_err());
        let job = received.try_recv().unwrap();
        assert_eq!((job.id, job.session), (second, 7));
        assert!(received.try_recv().is_err());
    }

    #[test]
    fn repeated_failed_openings_neither_alert_nor_fill_the_journal() {
        let (tx, rx) = mpsc::channel();
        for _ in 0..5 {
            tx.send(WorkerEvent::Searching).unwrap();
            tx.send(WorkerEvent::NotFound("casque muet".into()))
                .unwrap();
        }
        drop(tx);
        let shared = Mutex::new(Shared::default());
        let mut alerts = 0;
        pump_with(
            rx,
            &shared,
            |_| {},
            || 1,
            |alert, _| alerts += usize::from(alert.is_some()),
        );
        assert_eq!(alerts, 0);
        assert!(shared.lock().unwrap().journal.entries().is_empty());
    }

    #[test]
    fn a_request_done_by_the_service_publishes_its_result() {
        let (commands, received) = mpsc::channel();
        let (events, published) = mpsc::channel();
        // Sans fichier : rien n'est écrit (jamais les données réelles, A01).
        let mut shared = Shared {
            events: Some(events),
            ..Shared::default()
        };
        assert!(shared.battery_file.is_none());
        let id = submit(Command::ClearBatteryHistory, 0, &mut shared, &commands).unwrap();
        assert!(received.try_recv().is_err());
        assert!(matches!(
            published.try_recv(),
            Ok(WorkerEvent::Done { id: done, outcome: Outcome::Applied, .. }) if done == id
        ));
    }

    /// Le widget et une fenêtre rouverte lisent `problem` ici : un ancien
    /// refus n'y reste pas quand les réglages suivants passent.
    #[test]
    fn an_accepted_setting_replaces_an_older_refusal() {
        let (commands, _received) = mpsc::channel();
        let mut shared = connected();
        shared.snapshot.problem = Some("Réglage refusé : occupé".into());
        // Demande refusée, ou faite par le service lui-même : rien ne change.
        assert!(submit(Command::SetAntiWind(true), 1, &mut shared, &commands).is_err());
        submit(Command::ClearJournal, 0, &mut shared, &commands).unwrap();
        assert!(shared.snapshot.problem.is_some());
        submit(Command::SetAntiWind(true), 0, &mut shared, &commands).unwrap();
        assert_eq!(shared.snapshot.problem, None);
    }

    #[test]
    fn a_device_is_targeted_by_its_opaque_id() {
        // F05 : deux « Téléphone », liste dans un autre ordre que celui vu
        // par l'interface : l'identifiant désigne le bon appareil.
        let mut shared = connected();
        let first = Connection::synthetic(1, "Téléphone", true);
        let second = Connection::synthetic(2, "Téléphone", false);
        let wanted = second.opaque_id();
        shared.devices = vec![second.clone(), first.clone()];
        let toggle = |index, device| Command::ToggleConnection {
            index,
            name: "Téléphone".into(),
            connect: true,
            device,
        };
        match to_worker(toggle(1, Some(wanted)), &shared) {
            Ok(WorkerCommand::ToggleConnection { device, .. }) => {
                assert!(device.same_device(&second));
            }
            other => panic!("{other:?}"),
        }
        // Ancienne forme : position et nom ambigus, refusée.
        assert!(to_worker(toggle(1, None), &shared).is_err());
        // Appareil disparu de la liste : refusé.
        let gone = Connection::synthetic(9, "Téléphone", false).opaque_id();
        assert!(to_worker(toggle(0, Some(gone)), &shared).is_err());
    }

    #[test]
    fn two_clients_each_get_their_own_result() {
        // F13 : faux worker et deux clients simultanés. Chaque demande reçoit
        // son résultat, malgré les événements de l'autre et une notification
        // intercalée. (Pas d'événement d'état ni de connexion : ils
        // écriraient l'historique ou afficheraient une notification.)
        use momentum_client::tracker::wait_for;
        use momentum_core::device::DeviceInfo;
        use std::sync::Arc;
        use std::time::Duration;

        let shared = Arc::new(Mutex::new(connected()));
        let (commands, jobs) = mpsc::channel::<Job>();
        let (worker_tx, worker_rx) = mpsc::channel::<WorkerEvent>();
        std::thread::spawn(move || {
            for job in jobs {
                let _ = worker_tx.send(WorkerEvent::Info(DeviceInfo::default()));
                let outcome = match job.command {
                    WorkerCommand::SetAntiWind(true) => Outcome::Applied,
                    _ => Outcome::Refused("refusé par le casque".into()),
                };
                let _ = worker_tx.send(WorkerEvent::Done {
                    id: job.id,
                    outcome,
                    details: None,
                });
            }
        });
        let (a_tx, a_rx) = mpsc::channel();
        let (b_tx, b_rx) = mpsc::channel();
        let pumped = Arc::clone(&shared);
        std::thread::spawn(move || {
            pump(worker_rx, &pumped, |event| {
                let _ = a_tx.send(event.clone());
                let _ = b_tx.send(event.clone());
            });
        });
        let submit_as = |command| {
            let mut s = shared.lock().unwrap();
            submit(command, 0, &mut s, &commands).unwrap()
        };
        let a = submit_as(Command::SetAntiWind(true));
        let b = submit_as(Command::SetAntiWind(false));
        let wait = Duration::from_secs(5);
        assert_eq!(
            wait_for(&a_rx, a, wait).map(|r| r.0),
            Some(Outcome::Applied)
        );
        assert!(matches!(
            wait_for(&b_rx, b, wait).map(|r| r.0),
            Some(Outcome::Refused(_))
        ));
    }
}
