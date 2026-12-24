//! Suivi des demandes d'une interface : envoyées, puis terminées par le
//! résultat qui porte leur numéro (`Event::Done`). Un autre événement ne
//! les termine pas (F01 de la revue), et un refus immédiat du service se
//! voit au lieu de laisser l'interface en attente (F03).

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use momentum_core::i18n::{tr, trf};

use crate::{Event, Outcome};

/// Demandes en cours d'une interface.
#[derive(Debug, Default)]
pub struct Tracker {
    /// Envoyées, numéro pas encore reçu.
    in_flight: usize,
    /// Acceptées, résultat attendu.
    pending: Vec<u64>,
    /// Dernier résultat système appartenant à cette interface.
    notice: Option<String>,
    /// Résultats arrivés avant leur numéro (le casque peut répondre avant
    /// que le fil d'envoi ne transmette le numéro).
    early: Vec<(u64, Outcome, Option<String>)>,
    // Les soumissions d'une fenêtre passent par une seule file FIFO.
    // Seule la dernière scène demandée peut modifier son bandeau.
    scene_position: Option<usize>,
    scene_id: Option<u64>,
    scene_result: Option<(String, bool)>,
    overflow: bool,
}

/// Résultats d'avance gardés au plus (ceux des autres interfaces passent
/// aussi par là tant qu'une demande attend son numéro).
const EARLY_MAX: usize = 32;

impl Tracker {
    /// Une demande vient de partir.
    pub fn sent(&mut self) {
        if self.in_flight == 0 {
            self.overflow = false;
            self.early.clear();
        }
        self.in_flight += 1;
    }

    pub fn sent_scene(&mut self) {
        self.sent();
        self.scene_position = Some(self.in_flight);
        self.scene_id = None;
        self.scene_result = None;
    }

    pub fn scene_pending(&self) -> bool {
        self.scene_position.is_some() || self.scene_id.is_some()
    }

    pub fn take_scene_result(&mut self) -> Option<(String, bool)> {
        self.scene_result.take()
    }

    fn advance(&mut self, id: Option<u64>) -> bool {
        self.in_flight = self.in_flight.saturating_sub(1);
        match self.scene_position {
            Some(1) => {
                self.scene_position = None;
                self.scene_id = id;
                true
            }
            Some(n) => {
                self.scene_position = Some(n - 1);
                false
            }
            None => false,
        }
    }

    /// Une demande attend encore son numéro ou son résultat.
    pub fn busy(&self) -> bool {
        self.in_flight > 0 || !self.pending.is_empty()
    }

    /// Numéro rendu par le service ; `Some` : message d'échec si le
    /// résultat était déjà arrivé et n'est pas un succès.
    pub fn submitted(&mut self, id: u64) -> Option<String> {
        let scene = self.advance(Some(id));
        if let Some(i) = self.early.iter().position(|(e, _, _)| *e == id) {
            let (_, outcome, details) = self.early.remove(i);
            return self.result(id, &outcome, details.as_deref());
        }
        if self.overflow {
            let message = Outcome::Unknown(tr("résultat précoce perdu, relire l'état").into())
                .describe_localized();
            if scene {
                self.scene_id = None;
                self.scene_result = Some((message.clone(), false));
            }
            return Some(message);
        }
        self.pending.push(id);
        None
    }

    /// Demande refusée tout de suite par le service : message à montrer.
    pub fn rejected(&mut self, reason: &str) -> String {
        if self.advance(None) {
            self.scene_result = Some((reason.to_owned(), false));
        }
        trf("refusé : {}", &[&reason])
    }

    /// Résultat publié par le service ; `Some` : message d'échec quand la
    /// demande est à cette interface et n'a pas abouti.
    pub fn done(&mut self, id: u64, outcome: &Outcome) -> Option<String> {
        self.done_with_details(id, outcome, None)
    }

    pub fn done_with_details(
        &mut self,
        id: u64,
        outcome: &Outcome,
        details: Option<&str>,
    ) -> Option<String> {
        if let Some(i) = self.pending.iter().position(|p| *p == id) {
            self.pending.remove(i);
            return self.result(id, outcome, details);
        }
        if self.in_flight > 0 {
            self.early
                .push((id, outcome.clone(), details.map(str::to_owned)));
            let excess = self.early.len().saturating_sub(EARLY_MAX);
            self.overflow |= excess > 0;
            self.early.drain(..excess);
        }
        None
    }

    fn result(&mut self, id: u64, outcome: &Outcome, details: Option<&str>) -> Option<String> {
        if self.scene_id == Some(id) {
            self.scene_id = None;
            let confirmed = matches!(outcome, Outcome::Applied);
            let text = if !confirmed && outcome.is_success() {
                Outcome::Unknown(tr("Relecture incomplète").into()).describe_localized()
            } else if confirmed {
                details
                    .map(str::to_owned)
                    .unwrap_or_else(|| outcome.describe_localized())
            } else if let Some(detail) = details {
                format!("{}\n{detail}", outcome.describe_localized())
            } else {
                outcome.describe_localized()
            };
            self.scene_result = Some((text.clone(), confirmed));
            return (!confirmed).then_some(text);
        }
        if matches!(outcome, Outcome::SystemRequested(_)) {
            self.notice = Some(outcome.describe_localized());
        }
        failure(outcome)
    }

    /// Résultat publié par le service : messages à montrer, avec le compte
    /// rendu d'une scène qui n'a pas abouti. Un autre événement n'en a pas.
    pub fn done_messages(&mut self, event: &Event) -> Vec<String> {
        let Event::Done {
            id,
            outcome,
            details,
        } = event
        else {
            return Vec::new();
        };
        let failure = self.done_with_details(*id, outcome, details.as_deref());
        failure.into_iter().chain(self.take_notice()).collect()
    }

    /// Message système réussi, uniquement pour une demande de cette interface.
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    /// Écoute reprise après une coupure : un résultat publié pendant celle-ci
    /// n'arrivera pas. Les demandes acceptées finissent en résultat inconnu
    /// (message rendu), sans être renvoyées ; celles dont le numéro est
    /// encore en route restent suivies.
    pub fn resumed(&mut self) -> Option<String> {
        let lost = std::mem::take(&mut self.pending);
        if lost.is_empty() {
            return None;
        }
        let message =
            Outcome::Unknown(tr("connexion perdue avant la relecture").into()).describe_localized();
        if self.scene_id.is_some_and(|id| lost.contains(&id)) {
            self.scene_id = None;
            self.scene_result = Some((message.clone(), false));
        }
        Some(message)
    }

    /// Service perdu : les résultats attendus n'arriveront pas.
    pub fn reset(&mut self) {
        let interrupted = self.scene_pending();
        *self = Self::default();
        if interrupted {
            self.scene_result = Some((
                Outcome::Unknown(tr("connexion perdue avant la relecture").into())
                    .describe_localized(),
                false,
            ));
        }
    }
}

/// Attend le résultat de la demande `id` parmi les événements du service
/// (abonnement pris avant l'envoi) : tout autre événement est ignoré, même
/// un `Done` d'une autre demande. `None` : rien dans le délai (résultat
/// inconnu) ou service perdu.
pub fn wait_for(
    events: &Receiver<Event>,
    id: u64,
    timeout: Duration,
) -> Option<(Outcome, Option<String>)> {
    let deadline = Instant::now() + timeout;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match events.recv_timeout(left).ok()? {
            Event::Done {
                id: done,
                outcome,
                details,
            } if done == id => return Some((outcome, details)),
            _ => {}
        }
    }
}

/// Code de sortie d'un outil en ligne de commande pour ce résultat :
/// 0 réussite confirmée, 1 refus ou annulation (rien n'a changé), 2 non
/// appliqué (relu autrement), 3 résultat inconnu (à relire).
pub fn exit_code(outcome: Option<&Outcome>) -> i32 {
    match outcome {
        Some(
            Outcome::Applied
            | Outcome::AlreadySatisfied
            | Outcome::Acknowledged
            | Outcome::SystemRequested(_),
        ) => 0,
        Some(Outcome::Refused(_) | Outcome::Cancelled(_)) => 1,
        Some(Outcome::NotApplied(_)) => 2,
        Some(Outcome::Unknown(_)) | None => 3,
    }
}

fn failure(outcome: &Outcome) -> Option<String> {
    (!outcome.is_success()).then(|| outcome.describe_localized())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_local_scene_controls_the_banner() {
        for early in [true, false] {
            let mut t = Tracker::default();
            t.sent();
            t.sent_scene();
            t.submitted(1);
            let lost = Outcome::Unknown("perte simulée".into());
            if early {
                t.done_with_details(7, &lost, Some("Test"));
            }
            t.submitted(7);
            if !early {
                t.done_with_details(7, &lost, Some("Test"));
            }
            t.done_with_details(99, &Outcome::Applied, Some("Autre fenêtre"));
            let (message, ok) = t.take_scene_result().unwrap();
            assert!(!ok && message.contains("Test"));
            assert!(!t.scene_pending());
            t.sent_scene();
            t.sent_scene();
            t.submitted(8);
            t.submitted(9);
            t.done(8, &Outcome::Applied);
            assert!(t.scene_pending() && t.take_scene_result().is_none());
            t.done(9, &Outcome::Acknowledged);
            assert!(!t.take_scene_result().unwrap().1);
            t.sent_scene();
            t.rejected("refus");
            assert!(!t.take_scene_result().unwrap().1);
            t.sent_scene();
            t.reset();
            assert!(!t.take_scene_result().unwrap().1);
        }
    }

    /// Scène partielle : le compte rendu dit quel réglage est en cause.
    #[test]
    fn a_partial_scene_names_the_failed_setting() {
        let done = |id| Event::Done {
            id,
            outcome: Outcome::NotApplied("scène appliquée en partie".into()),
            details: Some("✓ Audio spatial\n✗ Anti-vent : refusé".into()),
        };
        let mut t = Tracker::default();
        t.sent_scene();
        assert_eq!(t.submitted(7), None);
        // Scène demandée par une autre interface.
        assert!(t.done_messages(&done(99)).is_empty());
        assert_eq!(t.take_scene_result(), None);
        let text =
            "non appliqué : scène appliquée en partie\n✓ Audio spatial\n✗ Anti-vent : refusé";
        assert_eq!(t.done_messages(&done(7)), [text]);
        assert_eq!(t.take_scene_result(), Some((text.into(), false)));
        assert!(t.done_messages(&Event::Searching).is_empty());
    }

    #[test]
    fn system_notice_is_matched_even_when_done_precedes_the_number() {
        let outcome = Outcome::SystemRequested("paramètres Bluetooth ouverts (simulation)".into());
        for early in [false, true] {
            let mut tracker = Tracker::default();
            tracker.sent();
            tracker.done(99, &outcome);
            assert_eq!(tracker.take_notice(), None);
            if early {
                tracker.done(7, &outcome);
            }
            assert_eq!(tracker.submitted(7), None);
            if !early {
                tracker.done(7, &outcome);
            }
            assert_eq!(tracker.take_notice(), Some(outcome.describe()));
            assert_eq!(tracker.take_notice(), None);
            assert!(!tracker.busy());
            assert_eq!(exit_code(Some(&outcome)), 0);
        }
    }

    #[test]
    fn audit_early_results_are_bounded_without_staying_busy() {
        for n in [32, 33, 100] {
            let mut t = Tracker::default();
            t.sent();
            t.sent();
            for id in 1..=n {
                t.done(id, &Outcome::Applied);
            }
            assert_eq!(t.submitted(1).is_some(), n > 32);
            assert!(t.busy());
            assert_eq!(t.submitted(n), None);
            assert!(!t.busy());
            t.sent();
            assert_eq!(t.submitted(101), None);
            assert!(t.busy());
            t.reset();
            assert!(!t.busy());
        }
    }

    #[test]
    fn only_its_own_result_ends_a_request() {
        let mut t = Tracker::default();
        t.sent();
        assert!(t.busy());
        assert_eq!(t.submitted(7), None);
        // Résultat d'une autre interface : sans effet.
        assert_eq!(t.done(3, &Outcome::Refused("x".into())), None);
        assert!(t.busy());
        assert_eq!(t.done(7, &Outcome::Applied), None);
        assert!(!t.busy());
    }

    #[test]
    fn failures_and_refusals_are_reported() {
        let mut t = Tracker::default();
        t.sent();
        assert_eq!(t.rejected("casque absent"), "refusé : casque absent");
        assert!(!t.busy());
        t.sent();
        t.submitted(1);
        assert_eq!(
            t.done(1, &Outcome::Unknown("connexion perdue".into()))
                .as_deref(),
            Some("résultat inconnu : connexion perdue")
        );
        assert!(!t.busy());
    }

    #[test]
    fn a_result_before_its_number_is_kept() {
        let mut t = Tracker::default();
        t.sent();
        assert_eq!(
            t.done(4, &Outcome::NotApplied("relu autrement".into())),
            None
        );
        assert_eq!(
            t.submitted(4).as_deref(),
            Some("non appliqué : relu autrement")
        );
        assert!(!t.busy());
    }

    #[test]
    fn a_command_line_waits_for_its_own_result() {
        // F01/F13 : notification de batterie, résultat d'une autre demande,
        // puis refus tardif de la sienne : c'est ce refus qui compte.
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(Event::State(momentum_core::device::HeadsetState::default()))
            .unwrap();
        tx.send(Event::Done {
            id: 8,
            outcome: Outcome::Applied,
            details: None,
        })
        .unwrap();
        tx.send(Event::Done {
            id: 9,
            outcome: Outcome::Refused("casque absent".into()),
            details: None,
        })
        .unwrap();
        let (outcome, _) = wait_for(&rx, 9, Duration::from_secs(1)).unwrap();
        assert_eq!(outcome, Outcome::Refused("casque absent".into()));
        assert_eq!(exit_code(Some(&outcome)), 1);
        // Rien pour la demande 10 : résultat inconnu, code 3.
        assert_eq!(wait_for(&rx, 10, Duration::from_millis(20)), None);
        assert_eq!(exit_code(None), 3);
        assert_eq!(exit_code(Some(&Outcome::Applied)), 0);
        assert_eq!(exit_code(Some(&Outcome::NotApplied("x".into()))), 2);
    }

    #[test]
    fn losing_the_service_ends_the_wait() {
        let mut t = Tracker::default();
        t.sent();
        t.submitted(2);
        t.reset();
        assert!(!t.busy());
    }

    #[test]
    fn a_resumed_listening_ends_accepted_requests_only() {
        let mut t = Tracker::default();
        // Premier état reçu : rien en attente, sans effet.
        assert_eq!(t.resumed(), None);
        t.sent_scene();
        t.submitted(7);
        t.sent();
        assert!(t.resumed().is_some());
        assert!(!t.scene_pending() && !t.take_scene_result().unwrap().1);
        // La deuxième demande reçoit son numéro après la reprise.
        assert!(t.busy());
        assert_eq!(t.submitted(8), None);
        assert!(t.busy());
        assert_eq!(t.done(8, &Outcome::Applied), None);
        assert!(!t.busy());
    }
}
