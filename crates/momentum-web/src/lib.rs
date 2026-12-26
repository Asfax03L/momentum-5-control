//! Séquence fermée de lectures documentées. Le navigateur possède le port.

use momentum_core::device::{VALIDATED_FIRMWARE, VALIDATED_MODEL_PREFIX};
use momentum_core::i18n::{Lang, set_language};
use momentum_core::protocol::command::get;
use momentum_core::protocol::messages::{parse_battery, parse_firmware_version, parse_model_name};
use momentum_core::protocol::{CommandId, Frame, FrameDecoder, VENDOR_SENNHEISER};
use wasm_bindgen::prelude::*;

#[cfg(feature = "vecteurs")]
mod vectors;
#[cfg(feature = "vecteurs")]
pub use vectors::compare_vectors;

#[derive(Clone, Copy)]
enum Step {
    Model,
    Firmware,
    Battery,
}

impl Step {
    fn command(self) -> CommandId {
        match self {
            Self::Model => get::MODEL_NAME,
            Self::Firmware => get::FIRMWARE_VERSION,
            Self::Battery => get::BATTERY,
        }
    }
}

#[wasm_bindgen]
pub struct ReadSession {
    decoder: FrameDecoder,
    next: Option<Step>,
    pending: Option<Step>,
    model_confirmed: bool,
    firmware: Option<String>,
    battery: Option<u8>,
}

impl Default for ReadSession {
    fn default() -> Self {
        Self {
            decoder: FrameDecoder::new(),
            next: Some(Step::Model),
            pending: None,
            model_confirmed: false,
            firmware: None,
            battery: None,
        }
    }
}

#[wasm_bindgen]
impl ReadSession {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        // Le codec n'a pas à détecter la locale ou à ouvrir un fichier natif.
        set_language(Lang::Fr);
        Self::default()
    }

    pub fn request(&mut self) -> Result<Option<Vec<u8>>, String> {
        if self.pending.is_some() {
            return Err("Une lecture est déjà en cours.".into());
        }
        let Some(step) = self.next.take() else {
            return Ok(None);
        };
        let bytes = Frame::sennheiser_request(step.command())
            .encode()
            .map_err(|_| "Impossible de préparer la lecture.")?;
        self.pending = Some(step);
        Ok(Some(bytes))
    }

    pub fn receive(&mut self, bytes: &[u8]) -> Result<bool, String> {
        let step = self.pending.ok_or("Aucune lecture en cours.")?;
        if bytes.len() > 4096 {
            self.pending = None;
            self.decoder = FrameDecoder::new();
            return Err("Bloc de réponse trop volumineux.".into());
        }
        self.decoder.push(bytes);
        let command = step.command();
        while let Some(frame) = self.decoder.next_frame() {
            let Ok(frame) = frame else { continue };
            if frame.vendor != VENDOR_SENNHEISER {
                continue;
            }
            if frame.command != command.response() && frame.command != command.error() {
                continue;
            }
            // Un reste tamponné précède nécessairement la prochaine requête.
            self.pending = None;
            self.decoder = FrameDecoder::new();
            if frame.command == command.error() {
                return Err("Lecture refusée par le casque.".into());
            }
            self.accept(step, &frame.payload)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn model_confirmed(&self) -> bool {
        self.model_confirmed
    }

    pub fn firmware(&self) -> Option<String> {
        self.firmware.clone()
    }

    pub fn battery(&self) -> Option<u8> {
        self.battery
    }
}

impl ReadSession {
    fn accept(&mut self, step: Step, payload: &[u8]) -> Result<(), String> {
        match step {
            Step::Model => {
                let model = parse_model_name(payload).map_err(|_| "Modèle illisible.")?;
                if !model.starts_with(VALIDATED_MODEL_PREFIX) {
                    return Err("Le modèle MOMENTUM 5 n’a pas été confirmé.".into());
                }
                self.model_confirmed = true;
                self.next = Some(Step::Firmware);
            }
            Step::Firmware => {
                let (a, b, c) =
                    parse_firmware_version(payload).map_err(|_| "Micrologiciel illisible.")?;
                let firmware = format!("{a}.{b}.{c}");
                let supported = firmware == VALIDATED_FIRMWARE;
                self.firmware = Some(firmware);
                if !supported {
                    return Err("Micrologiciel hors périmètre de cet essai.".into());
                }
                self.next = Some(Step::Battery);
            }
            Step::Battery => {
                let battery = parse_battery(payload).map_err(|_| "Batterie illisible.")?;
                if battery > 100 {
                    return Err("Pourcentage de batterie hors limites.".into());
                }
                self.battery = Some(battery);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(command: CommandId, content: &[u8]) -> Vec<u8> {
        Frame::new(VENDOR_SENNHEISER, command.response(), content.to_vec())
            .encode()
            .unwrap()
    }

    #[test]
    fn only_three_documented_reads_in_order() {
        let mut session = ReadSession::new();
        for (command, content) in [
            (get::MODEL_NAME, &b"M5AEBT Black\0"[..]),
            (get::FIRMWARE_VERSION, &[0, 6, 0, 21, 0, 5]),
            (get::BATTERY, &[42]),
        ] {
            let wire = session.request().unwrap().unwrap();
            assert_eq!(wire, Frame::sennheiser_request(command).encode().unwrap());
            assert!(session.request().is_err());
            let answer = response(command, content);
            assert!(!session.receive(&answer[..4]).unwrap());
            assert!(session.receive(&answer[4..]).unwrap());
        }
        assert_eq!(session.battery(), Some(42));
        assert!(session.request().unwrap().is_none());
    }

    #[test]
    fn other_identity_or_bad_payload_stops_the_sequence() {
        let mut session = ReadSession::new();
        session.request().unwrap();
        assert!(
            session
                .receive(&response(get::MODEL_NAME, b"Autre modele"))
                .is_err()
        );
        assert!(session.request().unwrap().is_none());

        let mut session = ReadSession::new();
        session.request().unwrap();
        session
            .receive(&response(get::MODEL_NAME, b"M5AEBT"))
            .unwrap();
        session.request().unwrap();
        assert!(
            session
                .receive(&response(get::FIRMWARE_VERSION, &[0, 6, 0, 21, 0, 6]))
                .is_err()
        );
        assert_eq!(session.firmware().as_deref(), Some("6.21.6"));
        assert!(session.request().unwrap().is_none());
    }

    #[test]
    fn unrelated_responses_do_not_advance_or_carry_to_next_read() {
        let mut session = ReadSession::new();
        session.request().unwrap();
        let early = response(get::FIRMWARE_VERSION, &[0, 6, 0, 21, 0, 5]);
        assert!(!session.receive(&early).unwrap());
        let mut combined = response(get::MODEL_NAME, b"M5AEBT");
        combined.extend(&early);
        assert!(session.receive(&combined).unwrap());
        session.request().unwrap();
        assert!(!session.receive(&[]).unwrap());
    }
}
