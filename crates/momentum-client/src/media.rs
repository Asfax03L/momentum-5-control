//! Lecteurs multimédia du PC (pas le casque) : lecture/pause, piste
//! suivante ou précédente, et pause de tous les lecteurs (minuterie de
//! sommeil). Aucune commande n'est envoyée au casque.
//!
//! - Windows : sessions multimédia du système
//!   (`GlobalSystemMediaTransportControlsSessionManager`), celles que montre
//!   le panneau du volume ;
//! - Linux : lecteurs MPRIS du bus de session (`org.mpris.MediaPlayer2.*`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use momentum_core::i18n::tr;
pub use momentum_core::media::MediaAction;

/// Texte de l'erreur « aucun lecteur ».
fn no_player() -> String {
    tr("aucun lecteur multimédia ouvert").to_string()
}

/// Applique l'action ; renvoie le nombre de lecteurs concernés.
#[cfg(windows)]
pub fn send(action: MediaAction) -> Result<usize, String> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

    let run = || -> windows::core::Result<Option<usize>> {
        let manager = Manager::RequestAsync()?.join()?;
        if action == MediaAction::PauseAll {
            let sessions = manager.GetSessions()?;
            let mut count = 0;
            for i in 0..sessions.Size()? {
                if sessions.GetAt(i)?.TryPauseAsync()?.join()? {
                    count += 1;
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
        Ok(Some(count)) => Ok(count),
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
    for name in names.iter().filter(|n| n.as_str().starts_with(PREFIX)) {
        let proxy = zbus::Proxy::new(&connection, name.as_str().to_owned(), PATH, PLAYER).await?;
        let playing = proxy
            .get_property::<String>("PlaybackStatus")
            .await
            .is_ok_and(|s| s == "Playing");
        players.push((playing, proxy));
    }
    if players.is_empty() {
        return Ok(Err(no_player()));
    }
    if action == MediaAction::PauseAll {
        let mut count = 0;
        for (playing, proxy) in &players {
            if *playing && proxy.call_method("Pause", &()).await.is_ok() {
                count += 1;
            }
        }
        return Ok(Ok(count));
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

/// Minuterie de sommeil : au bout du délai, met en pause tous les lecteurs
/// du PC (rien n'est envoyé au casque). Un thread par démarrage ; un
/// nouveau départ ou une annulation rend caducs les précédents.
#[derive(Clone, Debug, Default)]
pub struct SleepTimer {
    generation: Arc<AtomicU64>,
    deadline: Arc<Mutex<Option<Instant>>>,
}

impl SleepTimer {
    /// Démarre (ou redémarre) la minuterie. `done` reçoit le résultat de la
    /// pause, dans le thread de la minuterie.
    pub fn start(
        &self,
        minutes: u16,
        done: impl FnOnce(Result<usize, String>) + Send + 'static,
    ) {
        let delay = Duration::from_secs(u64::from(minutes) * 60);
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        if let Ok(mut d) = self.deadline.lock() {
            *d = Some(Instant::now() + delay);
        }
        let current = Arc::clone(&self.generation);
        let deadline = Arc::clone(&self.deadline);
        let spawned = std::thread::Builder::new()
            .name("minuterie".into())
            .spawn(move || {
                std::thread::sleep(delay);
                if current.load(Ordering::SeqCst) != generation {
                    return;
                }
                if let Ok(mut d) = deadline.lock() {
                    *d = None;
                }
                done(send(MediaAction::PauseAll));
            });
        if spawned.is_err() {
            self.cancel();
        }
    }

    /// Annule la minuterie en cours.
    pub fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut d) = self.deadline.lock() {
            *d = None;
        }
    }

    /// Minutes restantes, `None` sans minuterie.
    pub fn remaining_minutes(&self) -> Option<u32> {
        let deadline = (*self.deadline.lock().ok()?)?;
        Some(momentum_core::media::remaining_minutes(
            deadline.saturating_duration_since(Instant::now()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
