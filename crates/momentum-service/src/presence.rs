//! Ce que les scènes automatiques observent sur le PC : programmes lancés
//! et réseaux connectés. Lecture seule ; rien n'est enregistré ni
//! journalisé (les noms restent en mémoire le temps de la comparaison).
//!
//! - Windows : instantané des processus (ToolHelp) et réseaux connectés
//!   (Network List Manager : nom du profil réseau, en général le nom du
//!   Wi-Fi, sans demander l'autorisation de localisation) ;
//! - Linux : `/proc` (programme de chaque processus de la session) et
//!   connexions actives de NetworkManager (bus système). Dans le Flatpak,
//!   seuls les processus du bac à sable sont visibles.

#[derive(Debug)]
pub enum ObservationError {
    Unavailable,
    Partial,
}
pub type Observation = Result<Vec<String>, ObservationError>;

/// Noms des programmes en cours (`firefox.exe`, `firefox`…), sans doublon.
#[cfg(windows)]
pub fn running_programs() -> Observation {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    let mut list = Vec::new();
    // SAFETY: instantané des processus fermé en fin de lecture ; la
    // structure est initialisée avec sa taille, comme l'exige l'API.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return Err(ObservationError::Unavailable);
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut status = Process32FirstW(snapshot, &mut entry);
        while status.is_ok() {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            list.push(String::from_utf16_lossy(&entry.szExeFile[..len]));
            status = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
        if status.is_err_and(|e| {
            e.code() != windows::Win32::Foundation::ERROR_NO_MORE_FILES.to_hresult()
        }) {
            return Err(ObservationError::Partial);
        }
    }
    list.sort_unstable();
    list.dedup();
    Ok(list)
}

/// Noms des programmes en cours (`firefox`…), sans doublon.
#[cfg(target_os = "linux")]
pub fn running_programs() -> Observation {
    let mut list = Vec::new();
    let Ok(dir) = std::fs::read_dir("/proc") else {
        return Err(ObservationError::Unavailable);
    };
    for entry in dir {
        let entry = entry.map_err(|_| ObservationError::Partial)?;
        let path = entry.path();
        let is_pid = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
        if !is_pid {
            continue;
        }
        // Premier argument (nom complet) ; à défaut `comm` (15 caractères).
        let from_cmdline = std::fs::read(path.join("cmdline")).ok().and_then(|raw| {
            let first = raw.split(|&b| b == 0).next()?;
            let name = String::from_utf8_lossy(first);
            let base = name.rsplit('/').next()?.trim().to_string();
            (!base.is_empty()).then_some(base)
        });
        let name = from_cmdline.or_else(|| {
            std::fs::read_to_string(path.join("comm"))
                .ok()
                .map(|c| c.trim().to_string())
        });
        if let Some(name) = name.filter(|n| !n.is_empty()) {
            list.push(name);
        } else if path.exists() {
            return Err(ObservationError::Partial);
        }
    }
    list.sort_unstable();
    list.dedup();
    Ok(list)
}

/// Position du PC donnée par Windows, si l'utilisateur l'autorise ; au plus
/// une minute d'âge, dix secondes d'attente. Jamais journalisée ni envoyée
/// par le projet.
#[cfg(windows)]
pub fn position() -> Option<momentum_core::place::Position> {
    use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator};
    use windows::Foundation::TimeSpan;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    // TimeSpan compte par 100 ns.
    let seconds = |n: i64| TimeSpan {
        duration: n * 10_000_000,
    };
    // SAFETY: COM initialisé pour ce fil (sans effet s'il l'est déjà).
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let read = || -> windows::core::Result<Option<momentum_core::place::Position>> {
        if Geolocator::RequestAccessAsync()?.join()? != GeolocationAccessStatus::Allowed {
            return Ok(None);
        }
        let coordinate = Geolocator::new()?
            .GetGeopositionAsyncWithAgeAndTimeout(seconds(60), seconds(10))?
            .join()?
            .Coordinate()?;
        let point = coordinate.Point()?.Position()?;
        Ok(Some(momentum_core::place::Position {
            latitude: point.Latitude,
            longitude: point.Longitude,
            accuracy: coordinate.Accuracy()?,
        }))
    };
    read().ok().flatten()
}

/// Sous Linux, aucune source de position n'est utilisée.
#[cfg(target_os = "linux")]
pub fn position() -> Option<momentum_core::place::Position> {
    None
}

/// Noms des réseaux connectés (profils réseau de Windows).
#[cfg(windows)]
pub fn network_names() -> Observation {
    use windows::Win32::Networking::NetworkListManager::{
        INetwork, INetworkListManager, NLM_ENUM_NETWORK_CONNECTED, NetworkListManager,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    };

    let mut names = Vec::new();
    // SAFETY: COM initialisé pour ce thread (sans effet s'il l'est déjà) ;
    // les interfaces sont libérées par leur Drop.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(manager) =
            CoCreateInstance::<_, INetworkListManager>(&NetworkListManager, None, CLSCTX_ALL)
        else {
            return Err(ObservationError::Unavailable);
        };
        let Ok(networks) = manager.GetNetworks(NLM_ENUM_NETWORK_CONNECTED) else {
            return Err(ObservationError::Unavailable);
        };
        loop {
            let mut item: [Option<INetwork>; 1] = [None];
            let mut fetched = 0u32;
            networks
                .Next(&mut item, Some(&mut fetched))
                .map_err(|_| ObservationError::Partial)?;
            if fetched == 0 {
                break;
            }
            let name = item[0]
                .as_ref()
                .and_then(|n| n.GetName().ok())
                .ok_or(ObservationError::Partial)?;
            names.push(name.display().to_string());
        }
    }
    Ok(names)
}

/// Noms des connexions actives de NetworkManager (en général le nom du
/// Wi-Fi) ; une erreur ne signifie pas une déconnexion.
#[cfg(target_os = "linux")]
pub fn network_names() -> Observation {
    use dbus::blocking::Connection;
    use dbus::blocking::stdintf::org_freedesktop_dbus::Properties;
    use std::time::Duration;

    const NM: &str = "org.freedesktop.NetworkManager";
    let timeout = Duration::from_secs(2);
    let read = || -> Observation {
        let connection = Connection::new_system().map_err(|_| ObservationError::Unavailable)?;
        let manager = connection.with_proxy(NM, "/org/freedesktop/NetworkManager", timeout);
        let active: Vec<dbus::Path<'static>> = manager
            .get(NM, "ActiveConnections")
            .map_err(|_| ObservationError::Unavailable)?;
        let mut names = Vec::new();
        for path in active {
            let proxy = connection.with_proxy(NM, path, timeout);
            names.push(
                proxy
                    .get::<String>("org.freedesktop.NetworkManager.Connection.Active", "Id")
                    .map_err(|_| ObservationError::Partial)?,
            );
        }
        Ok(names)
    };
    read()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_program_itself_is_listed() {
        let own = std::env::current_exe().unwrap();
        let own = own.file_name().unwrap().to_string_lossy().to_lowercase();
        let programs = running_programs().unwrap();
        assert!(
            programs.iter().any(|p| p.to_lowercase() == own),
            "{own} absent de {} programmes",
            programs.len()
        );
        // Le fournisseur peut être indisponible sur le poste de test.
        let _ = network_names();
    }
}
