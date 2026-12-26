//! État de la clé USB BTD 700, en lecture seule (Rust pur).
//!
//! La clé répond à des questions sur un rapport HID du fabricant (`0x34`,
//! page `0xFFA2`). Format décrit de façon concordante par trois projets
//! indépendants (`DuroCodes/btd700`, `sobalap/btd700ctl`,
//! `Ariazonaa/momentum-control`, relevé sur une clé en 3.11.0) ; aucun code
//! repris. Seules ces questions existent ici : ni changement de codec ou de
//! mode, ni diffusion, ni micrologiciel, ni réinitialisation.

use crate::i18n::tr;

pub const VENDOR_ID: u16 = 0x3542;
pub const PRODUCT_ID: u16 = 0x3001;
pub const USAGE_PAGE: u16 = 0xffa2;
/// Rapport HID, numéro compris.
pub const REPORT_SIZE: usize = 64;

const REPORT_ID: u8 = 0x34;
const REQUEST: u8 = 0xfe;
const RESPONSE: u8 = 0xff;

/// Questions posées à la clé. Toutes sont des lectures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    Mode,
    Codec,
    State,
    Quality,
    Firmware,
}

impl Query {
    pub const ALL: [Self; 5] = [
        Self::Firmware,
        Self::State,
        Self::Mode,
        Self::Codec,
        Self::Quality,
    ];

    const fn id(self) -> u8 {
        match self {
            Self::Mode => 0x01,
            Self::Codec => 0x05,
            Self::State => 0x06,
            Self::Quality => 0x08,
            Self::Firmware => 0x12,
        }
    }

    /// Rapport à envoyer : numéro, marque, question, longueur nulle.
    pub fn report(self) -> [u8; REPORT_SIZE] {
        let mut report = [0; REPORT_SIZE];
        report[0] = REPORT_ID;
        report[1] = REQUEST;
        report[2] = self.id();
        report
    }

    /// Données de la réponse à cette question. `None` : autre message (la
    /// clé en envoie d'elle-même), ou longueur impossible.
    pub fn answer(self, report: &[u8]) -> Option<&[u8]> {
        let [REPORT_ID, RESPONSE, id, length, data @ ..] = report else {
            return None;
        };
        (*id == self.id())
            .then(|| data.get(..usize::from(*length)))
            .flatten()
    }
}

/// Ce que la clé a répondu ; un champ absent n'a pas été lu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub firmware: Option<String>,
    pub state: Option<u8>,
    pub mode: Option<u8>,
    pub transport: Option<u8>,
    pub codecs: Option<u16>,
    pub quality: Option<(u8, u8)>,
}

impl Status {
    /// Clé simulée, pour la démonstration.
    pub fn demo() -> Self {
        Self {
            firmware: Some("3.11.0".into()),
            state: Some(3),
            mode: Some(0),
            transport: Some(1),
            codecs: Some(0b100),
            quality: Some((2, 2)),
        }
    }

    /// Range la réponse `data` à la question `query`.
    pub fn store(&mut self, query: Query, data: &[u8]) {
        match (query, data) {
            // Trois octets sur une clé en 3.11.0 ; un quatrième est décrit.
            (Query::Firmware, [major, minor, low, rest @ ..]) => {
                let patch = u16::from_le_bytes([*low, rest.first().copied().unwrap_or(0)]);
                self.firmware = Some(format!("{major}.{minor}.{patch}"));
            }
            (Query::State, [state, ..]) => self.state = Some(*state),
            (Query::Mode, [mode, rest @ ..]) => {
                self.mode = Some(*mode);
                self.transport = rest.first().copied();
            }
            (Query::Codec, [low, rest @ ..]) => {
                let high = rest.first().copied().unwrap_or(0);
                self.codecs = Some(u16::from_le_bytes([*low, high]));
            }
            (Query::Quality, [resolution, rate, ..]) => {
                self.quality = Some((*resolution, *rate));
            }
            _ => {}
        }
    }

    /// Lignes à afficher (intitulé, valeur) ; une valeur inconnue est montrée
    /// telle quelle, jamais devinée.
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        let unknown = |value: u8| format!("{} ({value})", tr("valeur inconnue"));
        let named = |names: &[&'static str], value: u8| {
            names
                .get(usize::from(value))
                .map_or_else(|| unknown(value), |name| tr(name).to_string())
        };
        let mut lines = Vec::new();
        if let Some(state) = self.state {
            let names = [
                "au repos",
                "casque déconnecté",
                "casque connecté",
                "lecture en cours",
                "appel en cours",
            ];
            lines.push((tr("État"), named(&names, state)));
        }
        if let Some(mode) = self.mode {
            let names = ["qualité", "faible latence", "diffusion (Auracast)"];
            lines.push((tr("Mode"), named(&names, mode)));
        }
        if let Some(transport) = self.transport {
            let names = [
                "aucune",
                "Bluetooth classique",
                "Bluetooth LE Audio",
                "deux appareils",
            ];
            lines.push((tr("Liaison"), named(&names, transport)));
        }
        if self.codecs == Some(0) {
            lines.push((tr("Codec"), tr("aucun son en cours").to_string()));
        } else if let Some(codecs) = self.codecs {
            const NAMES: [&str; 6] = [
                "SBC",
                "aptX",
                "aptX Adaptive",
                "aptX Lossless",
                "aptX Lite",
                "LC3",
            ];
            let bit = codecs.trailing_zeros() as usize;
            let name = NAMES.get(bit).map_or_else(
                || format!("{} (0x{codecs:04x})", tr("valeur inconnue")),
                |n| (*n).to_string(),
            );
            lines.push((tr("Codec"), name));
        }
        if let Some((resolution @ 1..=2, rate @ 1..=3)) = self.quality {
            let bits = [16, 24][usize::from(resolution) - 1];
            let khz = ["44,1", "48", "96"][usize::from(rate) - 1];
            lines.push((tr("Format"), format!("{bits} bits, {khz} kHz")));
        }
        if let Some(firmware) = &self.firmware {
            lines.push((tr("Micrologiciel de la clé"), firmware.clone()));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(id: u8, data: &[u8]) -> Vec<u8> {
        let mut r = vec![REPORT_ID, RESPONSE, id, data.len() as u8];
        r.extend(data);
        r.resize(REPORT_SIZE, 0);
        r
    }

    #[test]
    fn only_read_queries_exist() {
        // Écritures connues de la clé : codec, mode, diffusion, connexions…
        let writes = [0x02, 0x04, 0x07, 0x0a, 0x0c, 0x0e, 0x0f, 0x10, 0x11];
        for query in Query::ALL {
            let report = query.report();
            assert_eq!(&report[..2], &[0x34, 0xfe]);
            assert!(!writes.contains(&report[2]), "{query:?}");
            assert!(
                report[3..].iter().all(|b| *b == 0),
                "{query:?} : aucun argument"
            );
        }
    }

    #[test]
    fn answers_fill_the_status() {
        let mut status = Status::default();
        for (query, data) in [
            (Query::Firmware, &[3, 11, 0, 0][..]),
            (Query::State, &[3]),
            (Query::Mode, &[0, 1]),
            (Query::Codec, &[0b100, 0]),
            (Query::Quality, &[2, 2]),
        ] {
            let r = response(query.id(), data);
            status.store(query, query.answer(&r).expect("réponse"));
        }
        let values: Vec<_> = status.lines().into_iter().map(|(_, v)| v).collect();
        assert_eq!(
            values,
            [
                "lecture en cours",
                "qualité",
                "Bluetooth classique",
                "aptX Adaptive",
                "24 bits, 48 kHz",
                "3.11.0"
            ]
        );
    }

    /// Réponses d'une vraie clé (3.11.0), casque connecté sans lecture.
    #[test]
    fn a_real_key_at_rest() {
        let mut status = Status::default();
        for (query, report) in [
            (Query::Firmware, [0x34, 0xff, 0x12, 3, 3, 0x0b, 0]),
            (Query::State, [0x34, 0xff, 0x06, 1, 2, 0, 0]),
            (Query::Mode, [0x34, 0xff, 0x01, 3, 0, 3, 1]),
            (Query::Codec, [0x34, 0xff, 0x05, 1, 0, 0, 0]),
            (Query::Quality, [0x34, 0xff, 0x08, 2, 2, 2, 0]),
        ] {
            status.store(query, query.answer(&report).expect("réponse"));
        }
        let values: Vec<_> = status.lines().into_iter().map(|(_, v)| v).collect();
        assert_eq!(
            values,
            [
                "casque connecté",
                "qualité",
                "deux appareils",
                "aucun son en cours",
                "24 bits, 48 kHz",
                "3.11.0"
            ]
        );
    }

    #[test]
    fn unexpected_messages_are_ignored() {
        let q = Query::State;
        // Événement spontané, autre question, autre rapport, longueur fausse.
        assert_eq!(q.answer(&[0x34, 0xfc, 0x06, 1, 3]), None);
        assert_eq!(q.answer(&response(0x05, &[4, 0])), None);
        assert_eq!(q.answer(&[0x07, 0xff, 0x06, 1, 3]), None);
        assert_eq!(q.answer(&[0x34, 0xff, 0x06, 200, 3]), None);
        assert_eq!(q.answer(&[]), None);

        let mut status = Status::default();
        for query in Query::ALL {
            status.store(query, &[]);
        }
        assert_eq!(status, Status::default());
        assert!(status.lines().is_empty());
        // Valeur inconnue : montrée, pas devinée.
        status.store(Query::State, &[42]);
        assert!(status.lines()[0].1.contains("42"));
        status.store(Query::Quality, &[9, 9]);
        assert_eq!(status.lines().len(), 1);
    }
}
