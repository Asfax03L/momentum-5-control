//! Client du service `momentum-daemon` par le canal nommé Windows
//! (protocole [`crate::wire`]). Même interface que le client D-Bus de Linux.

use std::time::Duration;

use momentum_core::i18n::trf;
use momentum_core::pipe::{ClientOutcome, request_named};

use crate::wire::{self, Reply, Request};
use crate::{ClientError, Command, Event, Snapshot};

/// Délai de réponse du service à une requête.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
/// Intervalle de relève des événements.
const POLL: Duration = Duration::from_millis(150);
/// Nouveaux essais d'une relève après une erreur passagère.
const POLL_RETRIES: usize = 3;

fn call(request: &Request) -> Result<Reply, ClientError> {
    let line = serde_json::to_string(request)? + "\n";
    match request_named(wire::pipe_name, &line, REQUEST_TIMEOUT).map_err(ClientError::Service)? {
        ClientOutcome::NoServer => Err(ClientError::NoService),
        ClientOutcome::Reply(text) => match serde_json::from_str(&text)? {
            Reply::Error(reason) => Err(ClientError::Service(reason)),
            reply => Ok(reply),
        },
    }
}

/// Événements suivant `seq`, avec le nouveau numéro ; `pause` précède chaque
/// essai et rend `false` si l'écoute doit s'arrêter. Une erreur passagère
/// fait redemander les mêmes événements : le service les garde, et les relire
/// est sans effet. `None` : fin de l'écoute (service disparu, ou événements
/// perdus).
fn next_events(
    seq: u64,
    pause: impl Fn() -> bool,
    mut call: impl FnMut(&Request) -> Result<Reply, ClientError>,
) -> Option<(u64, Vec<Event>)> {
    for _ in 0..=POLL_RETRIES {
        if !pause() {
            return None;
        }
        match call(&Request::Events { after: Some(seq) }) {
            Ok(Reply::Events {
                reset: false,
                seq,
                events,
            }) => return Some((seq, events)),
            Err(ClientError::Service(_) | ClientError::Json(_)) => {}
            _ => return None,
        }
    }
    None
}

fn unexpected(reply: Reply) -> ClientError {
    ClientError::Service(trf(
        "réponse inattendue du service : {}",
        &[&format!("{reply:?}")],
    ))
}

/// Connexion au service (sans état : une requête par appel).
pub struct Client;

impl Client {
    /// Vérifie que le service répond.
    pub fn connect() -> Result<Self, ClientError> {
        let client = Self;
        client.snapshot()?;
        Ok(client)
    }

    /// Comme [`Self::connect`] : sous Windows, rien ne démarre le service.
    pub fn connect_running() -> Result<Self, ClientError> {
        Self::connect()
    }

    /// État courant du casque vu par le service.
    pub fn snapshot(&self) -> Result<Snapshot, ClientError> {
        match call(&Request::Snapshot)? {
            Reply::Snapshot { snapshot, .. } => Ok(*snapshot),
            other => Err(unexpected(other)),
        }
    }

    /// Envoie une commande ; la réponse du casque arrive en [`Event`].
    pub fn send(&self, command: &Command) -> Result<(), ClientError> {
        match call(&Request::Command(command.clone()))? {
            Reply::Ok => Ok(()),
            other => Err(unexpected(other)),
        }
    }

    /// Envoie une commande suivie ; son résultat arrive en `Event::Done`
    /// avec le numéro rendu. `Err` : refusée tout de suite par le service.
    pub fn submit(&self, command: &Command, session: u64) -> Result<u64, ClientError> {
        match call(&Request::Submit {
            command: command.clone(),
            session,
        })? {
            Reply::Submitted { id } => Ok(id),
            other => Err(unexpected(other)),
        }
    }

    /// Événements du service, dans l'ordre (bloquant). L'itération s'arrête
    /// si le service disparaît ou si des événements ont été perdus : relire
    /// alors l'état avec [`Client::snapshot`].
    pub fn events(&self) -> Result<impl Iterator<Item = Event> + use<>, ClientError> {
        self.events_until(|| false)
    }

    /// Comme [`Self::events`], et s'arrête aussi entre deux relèves dès que
    /// `stopped` est vrai : une interface fermée n'attend pas l'événement
    /// suivant pour libérer son fil.
    pub fn events_until<F: Fn() -> bool>(
        &self,
        stopped: F,
    ) -> Result<impl Iterator<Item = Event> + use<F>, ClientError> {
        let mut seq = match call(&Request::Events { after: None })? {
            Reply::Events { seq, .. } => seq,
            other => return Err(unexpected(other)),
        };
        let mut pending = std::collections::VecDeque::new();
        Ok(std::iter::from_fn(move || {
            loop {
                if let Some(event) = pending.pop_front() {
                    return Some(event);
                }
                let pause = || {
                    std::thread::sleep(POLL);
                    !stopped()
                };
                let (last, events) = next_events(seq, pause, call)?;
                seq = last;
                pending.extend(events);
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Relève à partir du numéro 4 : `failures` erreurs passagères, puis
    /// deux événements. Rend aussi le nombre d'appels.
    fn relieve(failures: usize) -> (Option<(u64, Vec<Event>)>, usize) {
        let mut calls = 0;
        let found = next_events(
            4,
            || true,
            |request| {
                calls += 1;
                // Toujours le même numéro : aucun événement sauté.
                assert!(matches!(request, Request::Events { after: Some(4) }));
                if calls <= failures {
                    return Err(ClientError::Service("délai dépassé".into()));
                }
                Ok(Reply::Events {
                    reset: false,
                    seq: 6,
                    events: vec![Event::Searching, Event::NotFound("essai".into())],
                })
            },
        );
        (found, calls)
    }

    #[test]
    fn a_passing_error_loses_no_event() {
        for failures in 0..=3 {
            let (found, _) = relieve(failures);
            let (seq, events) = found.expect("relève abandonnée");
            assert_eq!((seq, events.len()), (6, 2));
        }
        assert_eq!(relieve(10), (None, 4));
    }

    #[test]
    fn a_lost_service_or_lost_events_end_the_listening_at_once() {
        for lost_service in [true, false] {
            let mut calls = 0;
            let found = next_events(
                4,
                || true,
                |_| {
                    calls += 1;
                    if lost_service {
                        return Err(ClientError::NoService);
                    }
                    Ok(Reply::Events {
                        reset: true,
                        seq: 1,
                        events: vec![],
                    })
                },
            );
            assert_eq!((found, calls), (None, 1));
        }
    }

    #[test]
    fn a_stopped_listening_asks_nothing_more() {
        let found = next_events(
            4,
            || false,
            |_| -> Result<Reply, ClientError> { panic!("requête après l'arrêt") },
        );
        assert_eq!(found, None);
    }
}
