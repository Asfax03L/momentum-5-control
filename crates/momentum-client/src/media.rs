//! Lecteurs multimédia du PC (pas le casque) : lecture/pause, piste
//! suivante ou précédente, et pause de tous les lecteurs (minuterie de
//! sommeil). Aucune commande n'est envoyée au casque.
//!
//! - Windows : sessions multimédia du système
//!   (`GlobalSystemMediaTransportControlsSessionManager`), celles que montre
//!   le panneau du volume ;
//! - Linux : lecteurs MPRIS du bus de session (`org.mpris.MediaPlayer2.*`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use momentum_core::i18n::tr;
pub use momentum_core::media::MediaAction;

fn pause_result(count: usize, failed: bool) -> Result<usize, String> {
    match (count, failed) {
        (_, false) => Ok(count),
        (0, true) => Err(tr("Pause non confirmée pour tous les lecteurs").into()),
        (_, true) => Err(momentum_core::i18n::trf(
            "Pause partielle, nombre de lecteurs mis en pause : {}",
            &[&count],
        )),
    }
}

/// Texte de l'erreur « aucun lecteur ».
fn no_player() -> String {
    tr("aucun lecteur multimédia ouvert").to_string()
}

/// Applique l'action ; renvoie le nombre de lecteurs concernés.
#[cfg(windows)]
pub fn send(action: MediaAction) -> Result<usize, String> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            // SAFETY: ce fil a initialisé WinRT et libéré les sessions.
            unsafe { RoUninitialize() };
        }
    }
    // SAFETY: chaque réussite est équilibrée par le garde sur ce même fil.
    let _apartment = match unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
        Ok(()) => Some(Apartment),
        Err(e) if e.code() == windows::Win32::Foundation::RPC_E_CHANGED_MODE => None,
        Err(e) => return Err(e.message()),
    };
    let mut partial = false;
    let mut run = || -> windows::core::Result<Option<usize>> {
        let manager = Manager::RequestAsync()?.join()?;
        if action == MediaAction::PauseAll {
            let sessions = manager.GetSessions()?;
            let mut count = 0;
            let size = sessions.Size()?;
            if size == 0 {
                return Ok(None);
            }
            for i in 0..size {
                use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status;
                let pause = || -> windows::core::Result<Option<bool>> {
                    let session = sessions.GetAt(i)?;
                    if session.GetPlaybackInfo()?.PlaybackStatus()? != Status::Playing {
                        return Ok(None);
                    }
                    Ok(Some(session.TryPauseAsync()?.join()?))
                };
                match pause() {
                    Ok(Some(true)) => count += 1,
                    Ok(None) => {}
                    Ok(Some(false)) | Err(_) => partial = true,
                }
            }
            return Ok(Some(count));
        }
        let Ok(session) = manager.GetCurrentSession() else {
            return Ok(None);
        };
        let done = match action {
            MediaAction::PlayPause => session.TryTogglePlayPauseAsync()?.join()?,
            MediaAction::Next => session.TrySkipNextAsync()?.join()?,
            MediaAction::Previous => session.TrySkipPreviousAsync()?.join()?,
            MediaAction::PauseAll => false,
        };
        Ok(Some(usize::from(done)))
    };
    match run() {
        Ok(Some(count)) => pause_result(count, partial),
        Ok(None) => Err(no_player()),
        Err(e) => Err(e.message()),
    }
}

/// Applique l'action ; renvoie le nombre de lecteurs concernés.
#[cfg(target_os = "linux")]
pub fn send(action: MediaAction) -> Result<usize, String> {
    zbus::block_on(send_mpris(action)).map_err(|e| e.to_string())?
}

#[cfg(target_os = "linux")]
async fn send_mpris(action: MediaAction) -> zbus::Result<Result<usize, String>> {
    const PREFIX: &str = "org.mpris.MediaPlayer2.";
    const PATH: &str = "/org/mpris/MediaPlayer2";
    const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

    let connection = zbus::Connection::session().await?;
    let names = zbus::fdo::DBusProxy::new(&connection)
        .await?
        .list_names()
        .await?;
    let mut players = Vec::new();
    let mut failed = false;
    for name in names.iter().filter(|n| n.as_str().starts_with(PREFIX)) {
        let proxy =
            match zbus::Proxy::new(&connection, name.as_str().to_owned(), PATH, PLAYER).await {
                Ok(p) => p,
                Err(e) if action != MediaAction::PauseAll => return Err(e),
                Err(_) => {
                    failed = true;
                    continue;
                }
            };
        let playing = match proxy.get_property::<String>("PlaybackStatus").await {
            Ok(status) => status == "Playing",
            Err(_) => {
                failed = true;
                false
            }
        };
        players.push((playing, proxy));
    }
    if players.is_empty() && !failed {
        return Ok(Err(no_player()));
    }
    if action == MediaAction::PauseAll {
        let mut count = 0;
        for (playing, proxy) in &players {
            if *playing {
                if proxy.call_method("Pause", &()).await.is_ok() {
                    count += 1;
                } else {
                    failed = true;
                }
            }
        }
        return Ok(pause_result(count, failed));
    }
    // Lecteur courant : le premier qui joue, sinon le premier trouvé.
    let index = players.iter().position(|(p, _)| *p).unwrap_or(0);
    let method = match action {
        MediaAction::PlayPause => "PlayPause",
        MediaAction::Next => "Next",
        _ => "Previous",
    };
    players[index].1.call_method(method, &()).await?;
    Ok(Ok(1))
}

/// Lance au plus deux opérations simultanées. Les clients réacheminent
/// le résultat sur leur boucle graphique, sans attendre le lecteur.
pub fn dispatch(
    action: MediaAction,
    done: impl FnOnce(Result<usize, String>) + Send + 'static,
) -> Result<(), String> {
    launch(move || send(action), done)
}

/// Réserve une place avant de créer une tâche de fond, y compris pour WinUI.
pub fn prepare(
    action: MediaAction,
) -> Result<impl FnOnce() -> Result<usize, String> + Send, String> {
    reserve(move || send(action))
}

fn reserve(
    work: impl FnOnce() -> Result<usize, String> + Send,
) -> Result<impl FnOnce() -> Result<usize, String> + Send, String> {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    struct Slot;
    impl Drop for Slot {
        fn drop(&mut self) {
            ACTIVE.fetch_sub(1, Ordering::Release);
        }
    }
    if ACTIVE.fetch_add(1, Ordering::Acquire) >= 2 {
        ACTIVE.fetch_sub(1, Ordering::Release);
        return Err(tr("Lecteurs occupés").to_string());
    }
    let slot = Slot;
    Ok(move || {
        let _slot = slot;
        work()
    })
}

fn launch(
    work: impl FnOnce() -> Result<usize, String> + Send + 'static,
    done: impl FnOnce(Result<usize, String>) + Send + 'static,
) -> Result<(), String> {
    let work = reserve(work)?;
    std::thread::Builder::new()
        .name("lecteur".into())
        .spawn(move || done(work()))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Chaque remplacement réveille l'attente précédente en fermant son canal.
/// Une pause déjà réservée sous le verrou ne peut plus être annulée.
#[derive(Clone, Debug, Default)]
pub struct SleepTimer {
    state: Arc<Mutex<TimerState>>,
}

#[derive(Debug, Default)]
struct TimerState {
    generation: u64,
    pending: Option<(Instant, std::sync::mpsc::Sender<()>)>,
}

impl TimerState {
    fn claim(&mut self, generation: u64) -> bool {
        self.generation == generation && self.pending.take().is_some()
    }
}

impl SleepTimer {
    pub fn start(&self, minutes: u16, done: impl FnOnce(Result<usize, String>) + Send + 'static) {
        self.schedule(Duration::from_secs(u64::from(minutes) * 60), move || {
            done(prepare(MediaAction::PauseAll).and_then(|pause| pause()))
        });
    }

    fn schedule(&self, delay: Duration, expire: impl FnOnce() + Send + 'static) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        state.generation = state.generation.wrapping_add(1);
        let generation = state.generation;
        let deadline = Instant::now() + delay;
        let (cancel, wait) = std::sync::mpsc::channel();
        state.pending = Some((deadline, cancel));
        let shared = Arc::downgrade(&self.state);
        let spawned = std::thread::Builder::new()
            .name("minuterie".into())
            .spawn(move || {
                if wait.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    != Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                {
                    return;
                }
                let Some(shared) = shared.upgrade() else {
                    return;
                };
                let Ok(mut state) = shared.lock() else { return };
                if !state.claim(generation) {
                    return;
                }
                drop(state);
                expire();
            });
        if spawned.is_err() {
            state.pending = None;
        }
    }

    pub fn cancel(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.pending = None;
        }
    }

    pub fn remaining_minutes(&self) -> Option<u32> {
        let deadline = self.state.lock().ok()?.pending.as_ref()?.0;
        Some(momentum_core::media::remaining_minutes(
            deadline.saturating_duration_since(Instant::now()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_wakeup_cannot_take_a_replacement_or_a_cancelled_pause() {
        let timer = SleepTimer::default();
        timer.schedule(Duration::from_secs(60), || panic!("ancienne minuterie"));
        let old = timer.state.lock().unwrap().generation;
        timer.schedule(Duration::from_secs(60), || panic!("minuterie annulée"));
        let current = {
            let mut state = timer.state.lock().unwrap();
            assert!(!state.claim(old));
            assert!(state.pending.is_some());
            state.generation
        };
        timer.cancel();
        assert!(!timer.state.lock().unwrap().claim(current));
    }

    #[test]
    fn partial_pause_reports_success_count() {
        assert_eq!(pause_result(0, false), Ok(0));
        assert_eq!(pause_result(2, false), Ok(2));
        assert!(pause_result(2, true).unwrap_err().contains('2'));
        assert_ne!(pause_result(0, true), pause_result(2, true));
        assert_ne!(pause_result(0, true), Err(no_player()));
    }

    #[test]
    fn audit_restart_cancel_and_expire_once() {
        let timer = SleepTimer::default();
        let (tx, rx) = std::sync::mpsc::channel();
        for _ in 0..100 {
            let tx = tx.clone();
            timer.schedule(Duration::from_secs(60), move || {
                let _ = tx.send(false);
            });
        }
        timer.cancel();
        timer.schedule(Duration::ZERO, move || {
            tx.send(true).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_secs(3)).unwrap());
        assert_eq!(timer.remaining_minutes(), None);
        assert!(matches!(
            rx.recv_timeout(Duration::from_secs(3)),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
        ));
    }

    #[test]
    fn audit_slow_player_does_not_block_second_action() {
        let (tx, rx) = std::sync::mpsc::channel();
        let (release, wait) = std::sync::mpsc::channel();
        let first = tx.clone();
        launch(
            move || {
                wait.recv_timeout(Duration::from_secs(5)).unwrap();
                Ok(1)
            },
            move |r| first.send(r).unwrap(),
        )
        .unwrap();
        // La fenêtre peut abandonner son travail avant même son exécution.
        let panel = prepare(MediaAction::Next).unwrap();
        assert!(prepare(MediaAction::Next).is_err());
        drop(panel);
        launch(|| Ok(2), move |r| tx.send(r).unwrap()).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), Ok(2));
        release.send(()).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), Ok(1));
    }

    #[test]
    fn cancel_clears_the_deadline() {
        let timer = SleepTimer::default();
        assert_eq!(timer.remaining_minutes(), None);
        timer.start(30, |_| {});
        assert_eq!(timer.remaining_minutes(), Some(30));
        timer.cancel();
        assert_eq!(timer.remaining_minutes(), None);
    }
}
