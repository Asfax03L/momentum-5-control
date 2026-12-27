//! Action du système, indépendante de la session RFCOMM et des écritures GAIA.
use momentum_core::request::Outcome;
use momentum_core::transport::reconnect::ReconnectError;

// Traduits à l'affichage (`Outcome::describe_localized`).
pub const LINUX_MESSAGE: &str = "Demande Bluetooth exécutée par BlueZ. Attendre la connexion du service ; la connexion audio reste à vérifier.";
pub const WINDOWS_MESSAGE: &str =
    "Son du casque rétabli : Windows l'annonce de nouveau comme sortie audio active.";
/// Repli quand le pilote audio ne connaît pas la demande.
pub const SETTINGS_MESSAGE: &str = "Paramètres Bluetooth ouverts : sélectionner le casque et cliquer sur Connecter. Windows ne fournit pas ici de reconnexion audio automatique fiable ; aucune connexion n'est confirmée.";
pub const USB_ONLY_MESSAGE: &str = "« Écouter seulement en USB » est activé : le désactiver dans « Connexion et audio » pour retrouver le son Bluetooth.";

/// Point d'entrée du service ; aucun accès système sans casque mémorisé.
pub fn request(remembered: Option<&str>) -> Outcome {
    request_with(remembered, platform)
}

fn request_with(
    remembered: Option<&str>,
    action: impl FnOnce(&str) -> Result<Outcome, ReconnectError>,
) -> Outcome {
    let Some(remembered) = remembered else {
        return Outcome::Refused(ReconnectError::NotRemembered.to_string());
    };
    match action(remembered) {
        Ok(outcome) => outcome,
        Err(error @ ReconnectError::Failed) => Outcome::Unknown(error.to_string()),
        Err(error) => Outcome::Refused(error.to_string()),
    }
}

#[cfg(target_os = "linux")]
fn platform(remembered: &str) -> Result<Outcome, ReconnectError> {
    use momentum_core::transport::reconnect::Reconnected;
    Ok(
        match momentum_core::transport::bluez_rfcomm::reconnect_remembered(remembered)? {
            Reconnected::Requested => Outcome::SystemRequested(LINUX_MESSAGE.into()),
            // Rien demandé : le casque est déjà connecté au PC.
            Reconnected::AlreadyConnected => Outcome::AlreadySatisfied,
        },
    )
}

#[cfg(windows)]
fn platform(_: &str) -> Result<Outcome, ReconnectError> {
    use crate::bluetooth_link::{Audio, restore_audio};
    // Écoute en USB seulement : le son Bluetooth est coupé exprès.
    if matches!(crate::bluetooth_audio::is_used(), Ok(Some(false))) {
        return Ok(Outcome::Refused(USB_ONLY_MESSAGE.into()));
    }
    match restore_audio() {
        Ok(Audio::AlreadyActive) => Ok(Outcome::AlreadySatisfied),
        Ok(Audio::Restored) => Ok(Outcome::SystemRequested(WINDOWS_MESSAGE.into())),
        // Pilote qui ne connaît pas la demande : les paramètres de Windows.
        Err(ReconnectError::Unavailable) => open_settings(),
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
fn open_settings() -> Result<Outcome, ReconnectError> {
    use windows::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::w;
    // SAFETY: fil dédié à cette action, sans objet COM préexistant. Le Shell
    // peut charger un gestionnaire d'URI qui exige un appartement STA.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
        .ok()
        .map_err(|_| ReconnectError::Unavailable)?;
    // SAFETY: chaînes UTF-16 statiques, aucun argument ou chemin utilisateur.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("ms-settings:bluetooth"),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // SAFETY: équilibre l'initialisation réussie sur ce même fil, y compris
    // en cas d'échec de ShellExecuteW ; aucun objet COM local à conserver.
    unsafe { CoUninitialize() };
    if result.0 as isize <= 32 {
        return Err(ReconnectError::Unavailable);
    }
    Ok(Outcome::SystemRequested(SETTINGS_MESSAGE.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_memory_refuses_without_executing_the_action() {
        assert!(matches!(
            request_with(None, |_| panic!("aucun appel système")),
            Outcome::Refused(_)
        ));
    }

    #[test]
    fn system_results_never_claim_gaia_or_audio_confirmation() {
        let catalogue = momentum_core::i18n::catalogue_entries();
        for message in [LINUX_MESSAGE, WINDOWS_MESSAGE, SETTINGS_MESSAGE] {
            let outcome = request_with(Some("empreinte fictive"), |_| {
                Ok(Outcome::SystemRequested(message.into()))
            });
            assert_eq!(outcome, Outcome::SystemRequested(message.into()));
            assert!(outcome.is_success());
            assert_eq!(outcome.describe(), message);
            assert!(catalogue.iter().any(|(fr, _)| fr == message), "{message}");
        }
        assert!(matches!(
            request_with(Some("fictif"), |_| Err(ReconnectError::Failed)),
            Outcome::Unknown(_)
        ));
        assert!(matches!(
            request_with(Some("fictif"), |_| Err(ReconnectError::Missing)),
            Outcome::Refused(_)
        ));
    }
}
