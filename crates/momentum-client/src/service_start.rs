//! Quand une interface peut démarrer le service, et quand elle attend
//! seulement qu'il revienne.
//!
//! Une interface qui s'ouvre démarre le service (activation D-Bus). Ensuite,
//! une nouvelle tentative toutes les quelques secondes ne doit pas relancer un
//! service arrêté volontairement : systemd relance déjà un service planté.
//! Dans le Flatpak, personne d'autre ne le relance : une seule tentative de
//! démarrage suit chaque disparition.

/// Suivi des tentatives de connexion d'une interface.
#[derive(Clone, Copy, Debug)]
pub struct StartPolicy {
    /// Service lancé dans le bac à sable Flatpak, sans systemd.
    sandboxed: bool,
    /// Service déjà joint au moins une fois.
    joined: bool,
    may_start: bool,
}

impl StartPolicy {
    pub fn new(sandboxed: bool) -> Self {
        Self {
            sandboxed,
            joined: false,
            may_start: true,
        }
    }

    /// Nouvelle tentative : `true` si elle peut démarrer le service.
    pub fn attempt(&mut self) -> bool {
        let start = self.may_start;
        if self.joined {
            self.may_start = false;
        }
        start
    }

    /// Service joint : il ne sera plus démarré d'office.
    pub fn connected(&mut self) {
        self.joined = true;
        self.may_start = false;
    }

    /// Service joint, puis disparu.
    pub fn lost(&mut self) {
        self.may_start = self.sandboxed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_is_started_until_the_first_success_only() {
        let mut policy = StartPolicy::new(false);
        assert!(policy.attempt());
        assert!(policy.attempt());
        policy.connected();
        // Arrêté volontairement, ou relancé par systemd : attendu seulement.
        policy.lost();
        assert!(!policy.attempt());
        assert!(!policy.attempt());
    }

    #[test]
    fn the_sandbox_tries_once_after_each_loss() {
        let mut policy = StartPolicy::new(true);
        assert!(policy.attempt());
        policy.connected();
        for _ in 0..2 {
            policy.lost();
            assert!(policy.attempt());
            assert!(!policy.attempt());
            policy.connected();
        }
    }
}
