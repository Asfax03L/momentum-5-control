//! Barre des tâches Windows : liste de raccourcis (clic droit sur l'icône)
//! pour appliquer une scène, et pastille de batterie sur l'icône.
//!
//! Une entrée de la liste relance cette interface avec `--scene <nom>` :
//! ce lancement envoie la scène au service par l'API (mêmes refus que
//! l'interface), attend son résultat, montre une notification s'il échoue,
//! puis se ferme sans ouvrir de fenêtre.

use momentum_core::i18n::{tr, translate, trf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use momentum_client::{Client, Command, Event, Snapshot};
use momentum_core::ui::battery_badge_rgba;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HGDIOBJ,
};
use windows::Win32::Storage::EnhancedStorage::PKEY_Title;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW,
    ITaskbarList3, ShellLink, TaskbarList,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO};
use windows::core::{HSTRING, Interface};

/// Argument d'une entrée de la liste de raccourcis.
pub const SCENE_FLAG: &str = "--scene";
/// Entrées de scène au plus (la liste de Windows est courte).
const MAX_SCENES: usize = 10;
/// Attente du service puis du résultat de la scène.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const RESULT_TIMEOUT: Duration = Duration::from_secs(60);
/// Attente du premier état du casque quand le service vient d'être lancé.
const FIRST_STATE_TIMEOUT: Duration = Duration::from_secs(15);
/// Même attente quand une recherche a déjà échoué : le casque est peut-être
/// en cours de lecture (son état n'est publié qu'ensuite).
const RETRY_STATE_TIMEOUT: Duration = Duration::from_secs(3);
/// Taille de la pastille (icône superposée, 16 × 16 à 100 %).
const BADGE_SIZE: u32 = 16;

/// Nom de scène passé par `--scene <nom>`, s'il y en a un.
pub fn scene_argument() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == SCENE_FLAG {
            return args.next();
        }
    }
    None
}

/// Applique la scène par le service (lancé au besoin), puis rend le code de
/// sortie : 0 si elle est appliquée.
pub fn apply_scene(name: &str, start_daemon: impl Fn() -> Result<(), String>) -> i32 {
    let result = submit_scene(name, start_daemon);
    match result {
        Ok(()) => 0,
        Err(reason) => {
            momentum_service::desktop::show_toast(&trf("Scène « {} »", &[&name]), &reason);
            1
        }
    }
}

fn submit_scene(name: &str, start_daemon: impl Fn() -> Result<(), String>) -> Result<(), String> {
    let client = connect(start_daemon)?;
    // Abonnement avant l'envoi : le résultat ne peut pas être manqué.
    let events = client.events().map_err(|e| e.to_string())?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for event in events {
            if tx.send(event).is_err() {
                break;
            }
        }
    });
    let snapshot = client.snapshot().map_err(|e| e.to_string())?;
    let id = submit_when_ready(&snapshot, &rx, state_timeout(&snapshot), || {
        client
            .submit(&Command::ApplyScene(name.to_string()), 0)
            .map_err(|e| trf("refusée : {}", &[&e]))
    })?;
    let deadline = Instant::now() + RESULT_TIMEOUT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(Event::Done {
                id: done, outcome, ..
            }) if done == id => {
                return if outcome.is_success() {
                    Ok(())
                } else {
                    Err(outcome.describe_localized())
                };
            }
            Ok(_) => {}
            Err(_) => return Err(tr("pas de réponse du service").to_string()),
        }
    }
}

/// Attente du premier état, plus courte après une recherche déjà ratée.
fn state_timeout(snapshot: &Snapshot) -> Duration {
    if snapshot.problem.is_some() {
        RETRY_STATE_TIMEOUT
    } else {
        FIRST_STATE_TIMEOUT
    }
}

/// Envoie la scène, une seule fois. Casque pas encore lu : le service la
/// refuserait, donc on attend d'abord `State` ou `NotFound`.
fn submit_when_ready(
    snapshot: &Snapshot,
    events: &Receiver<Event>,
    timeout: Duration,
    submit: impl FnOnce() -> Result<u64, String>,
) -> Result<u64, String> {
    if snapshot.state.is_none() {
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match events.recv_timeout(left) {
                Ok(Event::NotFound(reason)) => {
                    return Err(trf("Casque introuvable : {}", &[&translate(&reason)]));
                }
                Ok(Event::State(_)) => break,
                Ok(_) => {}
                // Délai dépassé : le service donnera sa propre raison.
                Err(_) => break,
            }
        }
    }
    submit()
}

/// Connexion au service, lancé s'il ne répond pas encore.
fn connect(start_daemon: impl Fn() -> Result<(), String>) -> Result<Client, String> {
    if let Ok(client) = Client::connect() {
        return Ok(client);
    }
    start_daemon()?;
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        match Client::connect() {
            Ok(client) => return Ok(client),
            Err(e) if Instant::now() >= deadline => {
                return Err(trf("service injoignable : {}", &[&e]));
            }
            Err(_) => {}
        }
    }
}

/// Liste de raccourcis : une entrée par scène (les premières), qui relance
/// cette interface avec `--scene`. Liste vide : retirée.
pub fn update_jump_list(scenes: &[String]) -> windows::core::Result<()> {
    let exe = HSTRING::from(
        std::env::current_exe()
            .map_err(|_| windows::core::Error::from_thread())?
            .as_os_str(),
    );
    // SAFETY: objets COM du shell sur le fil de l'interface (COM initialisé
    // par WinUI) ; chaînes HSTRING vivantes pendant les appels.
    unsafe {
        let list: ICustomDestinationList =
            CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
        // Noms sans guillemet seulement : l'argument est entre guillemets.
        let usable: Vec<&String> = scenes
            .iter()
            .filter(|s| !s.contains('"') && !s.trim().is_empty())
            .take(MAX_SCENES)
            .collect();
        if usable.is_empty() {
            return list.DeleteList(None);
        }
        let mut slots = 0u32;
        let _removed: IObjectArray = list.BeginList(&mut slots)?;
        let tasks: IObjectCollection =
            CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
        for name in usable {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&exe)?;
            link.SetArguments(&HSTRING::from(format!("{SCENE_FLAG} \"{name}\"")))?;
            link.SetIconLocation(&exe, 0)?;
            link.SetDescription(&HSTRING::from(trf(
                "Appliquer la scène « {} » au casque",
                &[&name],
            )))?;
            let store: IPropertyStore = link.cast()?;
            store.SetValue(
                &PKEY_Title,
                &PROPVARIANT::from(trf("Scène « {} »", &[&name]).as_str()),
            )?;
            store.Commit()?;
            tasks.AddObject(&link)?;
        }
        list.AddUserTasks(&tasks.cast::<IObjectArray>()?)?;
        list.CommitList()
    }
}

/// Pastille de batterie sur l'icône de la fenêtre dans la barre des tâches
/// (`None` : retirée, casque absent).
pub fn set_battery_badge(hwnd: HWND, level: Option<u8>) -> windows::core::Result<()> {
    // SAFETY: objet COM du shell sur le fil de l'interface ; l'icône créée
    // est détruite après l'appel (la barre des tâches en garde une copie).
    unsafe {
        let taskbar: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?;
        taskbar.HrInit()?;
        match level {
            None => taskbar.SetOverlayIcon(hwnd, HICON::default(), None),
            Some(level) => {
                let icon = badge_icon(level)?;
                let text = HSTRING::from(trf("Batterie du casque : {} %", &[&level]));
                let result = taskbar.SetOverlayIcon(hwnd, icon, &text);
                let _ = DestroyIcon(icon);
                result
            }
        }
    }
}

/// Icône Windows de la pastille (BGRA 32 bits avec alpha).
unsafe fn badge_icon(level: u8) -> windows::core::Result<HICON> {
    let rgba = battery_badge_rgba(level, BADGE_SIZE);
    let size = BADGE_SIZE as i32;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            // Négatif : lignes de haut en bas.
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    // SAFETY: section DIB de BADGE_SIZE² pixels 32 bits, remplie ci-dessous
    // dans ses limites ; bitmaps libérés après la création de l'icône.
    unsafe {
        let color = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u8>(), rgba.len());
        for (dst, src) in pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(rgba.as_chunks::<4>().0)
        {
            *dst = [src[2], src[1], src[0], src[3]];
        }
        let mask = CreateBitmap(size, size, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        });
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask.0));
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use momentum_core::device::HeadsetState;

    /// Résultat, nombre d'envois et événements encore à lire.
    fn submit(snapshot: &Snapshot, events: Vec<Event>) -> (Result<u64, String>, usize, usize) {
        let (tx, rx) = mpsc::channel();
        for event in events {
            tx.send(event).unwrap();
        }
        let mut sent = 0;
        let result = submit_when_ready(snapshot, &rx, Duration::from_millis(20), || {
            sent += 1;
            Ok(7)
        });
        (result, sent, rx.try_iter().count())
    }

    fn connected() -> Event {
        Event::Connected {
            name: "Essai".into(),
            headset_id: None,
            read_only: None,
            session: 1,
        }
    }

    #[test]
    fn a_scene_waits_for_the_first_state_of_a_new_service() {
        let starting = Snapshot::default();
        let state = Event::State(HeadsetState::default());
        assert_eq!(
            submit(&starting, vec![Event::Searching, connected(), state]),
            (Ok(7), 1, 0)
        );
        // Rien dans le délai : le service donne lui-même sa raison.
        assert_eq!(
            submit(&starting, vec![Event::Searching, connected()]),
            (Ok(7), 1, 0)
        );
        let (result, sent, _) = submit(
            &starting,
            vec![Event::Searching, Event::NotFound("casque éteint".into())],
        );
        assert!(result.unwrap_err().contains("casque éteint"));
        assert_eq!(sent, 0);
    }

    #[test]
    fn a_read_headset_gets_its_scene_at_once() {
        let snapshot = Snapshot {
            state: Some(HeadsetState::default()),
            ..Snapshot::default()
        };
        assert_eq!(submit(&snapshot, vec![Event::Searching]), (Ok(7), 1, 1));
    }

    #[test]
    fn a_headset_being_read_after_a_failed_search_gets_its_scene() {
        // Casque rallumé : l'ancien problème reste affiché pendant ses lectures.
        let snapshot = Snapshot {
            problem: Some("casque introuvable".into()),
            ..Snapshot::default()
        };
        let state = Event::State(HeadsetState::default());
        assert_eq!(submit(&snapshot, vec![connected(), state]), (Ok(7), 1, 0));
        assert!(state_timeout(&snapshot) < state_timeout(&Snapshot::default()));
    }
}
