//! Validation de développement. Cette API est absente du prototype livré.
use momentum_core::hex::from_hex;
use momentum_core::protocol::{Frame, FrameDecoder};
use serde_json::Value;
use wasm_bindgen::prelude::*;

fn bytes(value: &Value) -> Result<Vec<u8>, String> {
    let hex = value.as_str().ok_or("Octets absents du vecteur.")?;
    from_hex(hex).ok_or_else(|| "Hexadécimal invalide.".into())
}

#[wasm_bindgen]
pub fn compare_vectors(text: &str) -> Result<String, String> {
    let root: Value = serde_json::from_str(text).map_err(|_| "Vecteurs JSON invalides.")?;
    let vectors = root["vectors"]
        .as_array()
        .ok_or("Liste de vecteurs absente.")?;
    let mut passed = 0;
    let mut skipped = 0;
    for vector in vectors {
        match vector["kind"].as_str() {
            Some("frame") => {
                let wire = bytes(&vector["bytes"])?;
                let (frame, used) = Frame::decode(&wire).map_err(|_| "Trame refusée.")?;
                if used != wire.len()
                    || frame.payload != bytes(&vector["payload"])?
                    || frame.encode().as_ref() != Ok(&wire)
                {
                    return Err(format!("Écart à la trame {passed}."));
                }
            }
            Some("stream") => {
                let mut decoder = FrameDecoder::new();
                let mut decoded = Vec::new();
                for chunk in vector["chunks"].as_array().ok_or("Morceaux absents.")? {
                    decoder.push(&bytes(chunk)?);
                    while let Some(result) = decoder.next_frame() {
                        if let Ok(frame) = result {
                            decoded.push(frame.encode().map_err(|_| "Trame invalide.")?);
                        }
                    }
                }
                let expected: Vec<_> = vector["frames"]
                    .as_array()
                    .ok_or("Trames attendues absentes.")?
                    .iter()
                    .map(bytes)
                    .collect::<Result<_, _>>()?;
                if decoded != expected || decoder.pending() != bytes(&vector["remainder"])? {
                    return Err(format!("Écart au flux {passed}."));
                }
            }
            _ => {
                skipped += 1;
                continue;
            }
        }
        passed += 1;
    }
    if passed == 0 {
        return Err("Aucun vecteur de trame ou de flux.".into());
    }
    Ok(format!(
        "{passed} conformes, 0 écart, {skipped} hors périmètre"
    ))
}
