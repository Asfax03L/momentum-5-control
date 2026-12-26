//! Écoute en USB (Windows) : retire ou rend à Windows l'usage du casque comme
//! appareil audio Bluetooth. C'est un réglage de Windows (les cases de
//! l'onglet « Services » des propriétés Bluetooth), pas une commande du
//! casque : aucun octet GAIA. Le service GAIA des réglages n'est pas touché.

use momentum_core::i18n::{tr, trf};
use momentum_core::transport::windows_rfcomm::remembered_headset_address;
use windows::Win32::Devices::Bluetooth::{
    BLUETOOTH_ADDRESS, BLUETOOTH_ADDRESS_0, BLUETOOTH_DEVICE_INFO, BLUETOOTH_SERVICE_DISABLE,
    BLUETOOTH_SERVICE_ENABLE, BluetoothEnumerateInstalledServices, BluetoothGetDeviceInfo,
    BluetoothSetServiceState,
};
use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS, WIN32_ERROR};
use windows::core::GUID;

/// Service Bluetooth de numéro court `id` (UUID de base du Bluetooth SIG).
const fn service(id: u16) -> GUID {
    GUID::from_u128(((id as u128) << 96) | 0x0000_0000_0000_1000_8000_0080_5f9b_34fb)
}

/// Réception de musique (A2DP).
const AUDIO_SINK: GUID = service(0x110b);
/// Appels (HFP), l'ancien profil casque (HSP), et commandes de lecture
/// (AVRCP) : sans la musique, ils n'ont plus d'usage.
const OTHERS: [GUID; 4] = [
    service(0x111e),
    service(0x1108),
    service(0x110c),
    service(0x110e),
];

/// Services activés par Windows, demandés en une fois.
const MAX_SERVICES: usize = 64;

fn error(code: u32) -> String {
    windows::core::Error::from(WIN32_ERROR(code).to_hresult()).message()
}

fn headset() -> Result<Option<BLUETOOTH_DEVICE_INFO>, String> {
    let Some(address) = remembered_headset_address() else {
        return Ok(None);
    };
    let mut info = BLUETOOTH_DEVICE_INFO {
        dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
        Address: BLUETOOTH_ADDRESS {
            Anonymous: BLUETOOTH_ADDRESS_0 { ullLong: address },
        },
        ..Default::default()
    };
    // SAFETY: structure à la taille annoncée, vivante pendant l'appel.
    match unsafe { BluetoothGetDeviceInfo(None, &mut info) } {
        code if code == ERROR_SUCCESS.0 => Ok(Some(info)),
        code => Err(error(code)),
    }
}

fn enabled_services(info: &BLUETOOTH_DEVICE_INFO) -> Result<Vec<GUID>, String> {
    let mut services = vec![GUID::zeroed(); MAX_SERVICES];
    let mut count = MAX_SERVICES as u32;
    // SAFETY: tampon de `count` identifiants, vivant pendant l'appel.
    let code = unsafe {
        BluetoothEnumerateInstalledServices(None, info, &mut count, Some(services.as_mut_ptr()))
    };
    if code != ERROR_SUCCESS.0 && code != ERROR_MORE_DATA.0 {
        return Err(error(code));
    }
    services.truncate(count as usize);
    Ok(services)
}

/// Windows utilise-t-il le casque en audio Bluetooth ? `None` sans casque
/// mémorisé.
pub fn is_used() -> Result<Option<bool>, String> {
    let Some(info) = headset()? else {
        return Ok(None);
    };
    Ok(Some(enabled_services(&info)?.contains(&AUDIO_SINK)))
}

/// Demande à Windows d'utiliser (`true`) ou non le casque en audio Bluetooth,
/// puis relit. Prend jusqu'à une dizaine de secondes : hors du fil de
/// l'interface.
pub fn set_used(used: bool) -> Result<bool, String> {
    let info = headset()?.ok_or_else(|| tr("casque non mémorisé").to_string())?;
    let before = enabled_services(&info)?;
    let flag = if used {
        BLUETOOTH_SERVICE_ENABLE
    } else {
        BLUETOOTH_SERVICE_DISABLE
    };
    let set = |service: &GUID| {
        // SAFETY: structure et identifiant vivants pendant l'appel.
        unsafe { BluetoothSetServiceState(None, &info, service, flag) }
    };
    let mut first_error = None;
    for service in std::iter::once(&AUDIO_SINK).chain(&OTHERS) {
        if before.contains(service) == used {
            continue;
        }
        let code = set(service);
        // Un service que le casque n'offre pas ne peut pas être rendu : seule
        // la musique est indispensable.
        if code != ERROR_SUCCESS.0 && *service == AUDIO_SINK {
            first_error = Some(error(code));
        }
    }
    let after = enabled_services(&info)?.contains(&AUDIO_SINK);
    match first_error {
        Some(reason) if after != used => Err(trf("Windows a refusé : {}", &[&reason])),
        _ => Ok(after),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_identifiers_follow_the_bluetooth_base() {
        assert_eq!(
            AUDIO_SINK,
            GUID::from_u128(0x0000110b_0000_1000_8000_00805f9b34fb)
        );
        assert_eq!(
            OTHERS[0],
            GUID::from_u128(0x0000111e_0000_1000_8000_00805f9b34fb)
        );
    }

    /// Lecture seule, avec un casque déjà utilisé :
    /// `cargo test -p momentum-service -- --ignored bluetooth_audio --nocapture`.
    #[test]
    #[ignore = "casque appairé"]
    fn bluetooth_audio_state_is_readable() {
        println!("audio Bluetooth utilisé : {:?}", is_used().unwrap());
    }
}
