//! Reconnexion du son Bluetooth du casque (Windows) : la demande « Connecter »
//! des paramètres de Windows, envoyée au pilote audio. Aucune trame GAIA,
//! aucun appairage, aucun changement de sortie par défaut.
//!
//! Relevé le 27/12/2026 (Windows 11, pilote audio Intel, MOMENTUM 5) : après
//! « Déconnecter » dans les paramètres, le son tombe mais la liaison reste
//! ouverte, et les paramètres n'offrent plus « Connecter ». La demande faite
//! ici rétablit le son sans rallumer le casque, en 25 secondes environ. La
//! sortie change de pilote en route (celui de Windows, puis celui d'Intel) :
//! elle est donc relue à chaque fois, et la demande refaite de loin en loin.

use std::time::{Duration, Instant};

use momentum_core::transport::reconnect::ReconnectError;
use momentum_core::transport::windows_rfcomm::remembered_headset_identity;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_UNPLUGGED, IDeviceTopology,
    IMMDeviceEnumerator, MMDeviceEnumerator, eRender,
};
use windows::Win32::Media::KernelStreaming::{
    IKsControl, KSIDENTIFIER, KSIDENTIFIER_0, KSIDENTIFIER_0_0, KSPROPERTY_ONESHOT_RECONNECT,
    KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, STGM_READ,
};
use windows::core::{GUID, HSTRING};

/// Durée totale des tentatives : 23 et 25 s relevées sur un vrai casque.
const LIMIT: Duration = Duration::from_secs(60);
/// Intervalle entre deux lectures de l'état.
const POLL: Duration = Duration::from_secs(1);
/// Lectures entre deux demandes faites à la même sortie.
const POLLS_BEFORE_ASKING_AGAIN: u32 = 12;
/// Nom complet de la sortie (`PKEY_Device_FriendlyName`).
const FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

/// Le son du casque après la demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Audio {
    /// La sortie était déjà active : rien n'a été demandé.
    AlreadyActive,
    /// Windows a rendu la sortie active.
    Restored,
}

/// Une sortie du casque : son chemin vers le pilote et si elle est active.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Output {
    driver: String,
    active: bool,
}

/// Sortie Bluetooth du casque ? `driver` : chemin du pilote relié ; `name` :
/// nom affiché. Le pilote de Windows porte l'adresse, celui d'Intel non : le
/// nom départage alors. Câble et clé USB sont écartés, ils portent le même.
fn belongs(driver: &str, name: &str, address: &str, headset: &str) -> bool {
    let driver = driver.to_lowercase();
    if driver.contains(r"\\?\usb#") {
        return false;
    }
    let headset = headset.trim().to_lowercase();
    driver.contains(address)
        || (headset.chars().count() >= 3 && name.to_lowercase().contains(&headset))
}

/// Fait la demande à chaque sortie inactive dès qu'elle paraît, puis de loin
/// en loin, jusqu'à en voir une active ou jusqu'à la fin des tentatives.
fn restore_with(
    mut outputs: impl FnMut() -> Vec<Output>,
    mut ask: impl FnMut(&str) -> bool,
    mut wait: impl FnMut() -> bool,
) -> Result<Audio, ReconnectError> {
    let mut asked: Vec<(String, u32)> = Vec::new();
    let mut accepted = false;
    for poll in 0u32..=u32::MAX {
        let found = outputs();
        if found.iter().any(|o| o.active) {
            return Ok(if asked.is_empty() {
                Audio::AlreadyActive
            } else {
                Audio::Restored
            });
        }
        for Output { driver, .. } in found {
            match asked.iter_mut().find(|(known, _)| *known == driver) {
                Some((_, last)) if poll - *last < POLLS_BEFORE_ASKING_AGAIN => continue,
                Some((_, last)) => *last = poll,
                None => asked.push((driver.clone(), poll)),
            }
            accepted |= ask(&driver);
        }
        if !wait() {
            break;
        }
    }
    // Aucune sortie n'a pris la demande : ce pilote ne la connaît pas.
    Err(if accepted {
        ReconnectError::Failed
    } else {
        ReconnectError::Unavailable
    })
}

/// Rétablit le son Bluetooth du casque mémorisé. Bloquant, jusqu'à une
/// minute environ : hors du fil de l'interface.
pub fn restore_audio() -> Result<Audio, ReconnectError> {
    let (address, headset) = remembered_headset_identity().ok_or(ReconnectError::Missing)?;
    let address = format!("{address:012x}");
    // SAFETY: COM initialisé pour ce fil (sans effet s'il l'est déjà).
    let enumerator: IMMDeviceEnumerator = unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
    .map_err(|_| ReconnectError::Unavailable)?;
    let deadline = Instant::now() + LIMIT;
    restore_with(
        || headset_outputs(&enumerator, &address, &headset),
        |driver| request(&enumerator, driver),
        || {
            let more = Instant::now() + POLL < deadline;
            if more {
                std::thread::sleep(POLL);
            }
            more
        },
    )
}

/// Sorties du casque actives ou débranchées ; les anciennes sont ignorées.
fn headset_outputs(enumerator: &IMMDeviceEnumerator, address: &str, headset: &str) -> Vec<Output> {
    let mut found = Vec::new();
    // SAFETY: appels COM en lecture ; la chaîne rendue par Windows est copiée
    // puis libérée une seule fois.
    unsafe {
        let states = DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0);
        let Ok(list) = enumerator.EnumAudioEndpoints(eRender, states) else {
            return found;
        };
        for i in 0..list.GetCount().unwrap_or(0) {
            let Ok(device) = list.Item(i) else { continue };
            let name = device
                .OpenPropertyStore(STGM_READ)
                .and_then(|store| store.GetValue(&FRIENDLY_NAME))
                .map(|value| value.to_string())
                .unwrap_or_default();
            let Ok(driver) = device
                .Activate::<IDeviceTopology>(CLSCTX_ALL, None)
                .and_then(|topology| topology.GetConnector(0))
                .and_then(|connector| connector.GetDeviceIdConnectedTo())
            else {
                continue;
            };
            let path = driver.to_string().unwrap_or_default();
            CoTaskMemFree(Some(driver.0 as *const _));
            if belongs(&path, &name, address, headset) {
                found.push(Output {
                    driver: path,
                    active: device
                        .GetState()
                        .is_ok_and(|state| state == DEVICE_STATE_ACTIVE),
                });
            }
        }
    }
    found
}

/// Envoie « Connecter » au pilote ; `false` s'il ne connaît pas la demande.
fn request(enumerator: &IMMDeviceEnumerator, driver: &str) -> bool {
    let property = KSIDENTIFIER {
        Anonymous: KSIDENTIFIER_0 {
            Anonymous: KSIDENTIFIER_0_0 {
                Set: KSPROPSETID_BtAudio,
                Id: KSPROPERTY_ONESHOT_RECONNECT.0 as u32,
                Flags: KSPROPERTY_TYPE_GET,
            },
        },
    };
    let mut returned = 0;
    // SAFETY: identifiant de propriété vivant pendant l'appel ; cette demande
    // n'a pas de données.
    unsafe {
        enumerator
            .GetDevice(&HSTRING::from(driver))
            .and_then(|device| device.Activate::<IKsControl>(CLSCTX_ALL, None))
            .and_then(|control| {
                control.KsProperty(
                    &property,
                    size_of::<KSIDENTIFIER>() as u32,
                    std::ptr::null_mut(),
                    0,
                    &mut returned,
                )
            })
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADDRESS: &str = "020000000001";

    #[test]
    fn only_the_bluetooth_outputs_of_the_headset_are_asked() {
        let ours = |driver: &str, name: &str| belongs(driver, name, ADDRESS, "MOMENTUM 5 Salon");
        assert!(ours(
            r"{2}.\\?\bthenum#{0000110b}_localmfg&0002#6&1&0&020000000001_c00000000#x\src",
            "Casque"
        ));
        // Pilote Intel : pas d'adresse, le nom du casque.
        assert!(ours(
            r"{2}.\\?\intelaudio#ctlr_dev_e428#x\intcbttoporender_1_0",
            "Casque (MOMENTUM 5 Salon)"
        ));
        // Câble USB et clé BTD 700, autre casque, haut-parleurs.
        assert!(!ours(
            r"{2}.\\?\usb#vid_3542&pid_1004&mi_01#x\global",
            "Casque (MOMENTUM 5 Salon)"
        ));
        assert!(!ours(
            r"{2}.\\?\intelaudio#ctlr_dev_e428#x\intcbttoporender_2_0",
            "Casque (Autre)"
        ));
        // Nom absent ou trop court : l'adresse seule compte.
        assert!(!belongs(
            r"{2}.\\?\intelaudio#x",
            "Haut-parleurs",
            ADDRESS,
            ""
        ));
    }

    fn output(driver: &str, active: bool) -> Output {
        Output {
            driver: driver.into(),
            active,
        }
    }

    #[test]
    fn an_active_output_is_left_alone() {
        let result = restore_with(
            || vec![output("intel", true)],
            |_| panic!("aucune demande"),
            || panic!("aucune attente"),
        );
        assert_eq!(result, Ok(Audio::AlreadyActive));
    }

    /// Suite relevée sur le vrai casque : la sortie de Windows, puis celle
    /// d'Intel débranchée, puis active. Chaque sortie est demandée dès
    /// qu'elle paraît, puis laissée tranquille un moment.
    #[test]
    fn requests_leave_time_for_the_previous_one() {
        let polls = std::cell::Cell::new(0u32);
        let mut asked = Vec::new();
        let result = restore_with(
            || match polls.get() {
                0..2 => vec![output("windows", false)],
                2..4 => vec![],
                4..20 => vec![output("intel", false)],
                _ => vec![output("intel", true)],
            },
            |driver| {
                asked.push((polls.get(), driver.to_string()));
                true
            },
            || {
                polls.set(polls.get() + 1);
                true
            },
        );
        assert_eq!(result, Ok(Audio::Restored));
        let expected = [(0, "windows"), (4, "intel"), (16, "intel")];
        assert_eq!(asked, expected.map(|(n, d)| (n, d.to_string())));
    }

    #[test]
    fn a_failure_says_whether_the_driver_understood() {
        let run = |accepts: bool| {
            let mut turns = 3;
            restore_with(
                || vec![output("pilote", false)],
                |_| accepts,
                || {
                    turns -= 1;
                    turns > 0
                },
            )
        };
        assert_eq!(run(true), Err(ReconnectError::Failed));
        assert_eq!(run(false), Err(ReconnectError::Unavailable));
        // Casque absent de Windows : rien à demander.
        assert_eq!(
            restore_with(Vec::new, |_| panic!("rien"), || false),
            Err(ReconnectError::Unavailable)
        );
    }

    /// Lecture seule, casque appairé, sans afficher ni nom ni adresse :
    /// `cargo test -p momentum-service -- --ignored headset_outputs_are_seen --nocapture`.
    #[test]
    #[ignore = "casque appairé"]
    fn headset_outputs_are_seen() {
        let (address, headset) = remembered_headset_identity().expect("casque mémorisé");
        // SAFETY: COM initialisé pour ce fil.
        let enumerator: IMMDeviceEnumerator = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap()
        };
        let address = format!("{address:012x}");
        println!("nom Bluetooth : {} caractères", headset.chars().count());
        for output in headset_outputs(&enumerator, &address, &headset) {
            let intel = output.driver.contains("intelaudio");
            println!("sortie : Intel {intel}, active {}", output.active);
        }
    }
}
