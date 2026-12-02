//! Lecteurs multimédia du PC (pas le casque), en Rust pur : actions
//! proposées (menu de l'icône, panneau rapide, `ctl media`) et minuterie de
//! sommeil. L'envoi aux lecteurs du système est dans `momentum_client::media`.

use crate::i18n::{tr, trf};

/// Action sur les lecteurs multimédia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaAction {
    /// Lecture ou pause du lecteur courant.
    PlayPause,
    Next,
    Previous,
    /// Pause de tous les lecteurs (sans effet sur ceux déjà en pause).
    PauseAll,
}

impl MediaAction {
    /// Mot de `ctl media` : `lecture`, `suivant`, `precedent`, `pause`.
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "lecture" => Some(MediaAction::PlayPause),
            "suivant" => Some(MediaAction::Next),
            "precedent" | "précédent" => Some(MediaAction::Previous),
            "pause" => Some(MediaAction::PauseAll),
            _ => None,
        }
    }

    /// Libellé (menu, bouton, info-bulle).
    pub fn label(self) -> &'static str {
        match self {
            MediaAction::PlayPause => tr("Lecture ou pause"),
            MediaAction::Next => tr("Piste suivante"),
            MediaAction::Previous => tr("Piste précédente"),
            MediaAction::PauseAll => tr("Tout mettre en pause"),
        }
    }
}

/// Durées proposées pour la minuterie de sommeil, en minutes.
pub const SLEEP_TIMER_MINUTES: [u16; 6] = [15, 30, 45, 60, 90, 120];

/// Minutes restantes, arrondies au-dessus (« 1 min » jusqu'à la fin).
pub fn remaining_minutes(remaining: std::time::Duration) -> u32 {
    let secs = remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0);
    u32::try_from(secs.div_ceil(60)).unwrap_or(u32::MAX)
}

/// « Pause des lecteurs dans 12 min ».
pub fn sleep_timer_status(minutes_left: u32) -> String {
    trf("Pause des lecteurs dans {} min", &[&minutes_left])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn words_of_ctl() {
        assert_eq!(MediaAction::parse("lecture"), Some(MediaAction::PlayPause));
        assert_eq!(MediaAction::parse("precedent"), Some(MediaAction::Previous));
        assert_eq!(MediaAction::parse("pause"), Some(MediaAction::PauseAll));
        assert_eq!(MediaAction::parse("stop"), None);
    }

    #[test]
    fn remaining_minutes_round_up() {
        assert_eq!(remaining_minutes(Duration::from_secs(0)), 0);
        assert_eq!(remaining_minutes(Duration::from_millis(1)), 1);
        assert_eq!(remaining_minutes(Duration::from_secs(60)), 1);
        assert_eq!(remaining_minutes(Duration::from_secs(61)), 2);
        assert_eq!(remaining_minutes(Duration::from_secs(30 * 60)), 30);
    }
}
