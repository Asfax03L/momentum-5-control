//! Mise à jour en un clic (Windows, application installée) : télécharge
//! l'installateur de la publication, vérifie sa taille et son empreinte, puis
//! le lance sans fenêtre. L'installateur arrête l'application, la remplace et
//! la relance (`/RELANCER`). Rien ne part sans un clic.

use std::path::{Path, PathBuf};
use std::process::Command;

use momentum_core::i18n::{tr, trf};
use momentum_core::update_check::{Installer, USER_AGENT};

/// Dossier d'installation (celui de l'installateur et d'installer.ps1).
const INSTALL_DIR: &str = r"Programs\momentum-ctl-win";
/// Dossier de travail, sous le dossier temporaire de l'utilisateur.
const WORK_DIR: &str = "momentum-5-control-mise-a-jour";

fn work_dir() -> PathBuf {
    std::env::temp_dir().join(WORK_DIR)
}

/// L'application tourne depuis son dossier d'installation : la version
/// portable et les essais ne se mettent pas à jour ainsi.
pub fn installed() -> bool {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return false;
    };
    std::env::current_exe().is_ok_and(|exe| is_installed_at(&exe, Path::new(&local)))
}

fn is_installed_at(exe: &Path, local: &Path) -> bool {
    let expected = local.join(INSTALL_DIR);
    exe.parent().is_some_and(|dir| {
        dir.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&expected.to_string_lossy())
    })
}

/// Efface l'installateur d'une mise à jour précédente.
pub fn clean() {
    let _ = std::fs::remove_dir_all(work_dir());
}

/// Télécharge, vérifie et lance l'installateur. Bloquant : hors du fil de
/// l'interface. Si tout va bien, l'installateur arrête ce programme avant la
/// fin ; un retour est donc toujours la raison d'un échec.
pub fn install(installer: &Installer, autostart: bool) -> String {
    let started = download(installer).and_then(|bytes| {
        check(&bytes, installer)?;
        let dir = work_dir();
        clean();
        let path = dir.join(&installer.name);
        std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&path, &bytes))
            .map_err(|e| e.to_string())?;
        run(&path, autostart)
    });
    let reason = match started {
        Err(reason) => reason,
        // 1 : l'installateur a refusé de commencer (prérequis absents).
        Ok(Some(1)) => tr("il manque un composant de Microsoft ; ouvrez la publication et lancez l'installateur à la main, il dira lequel").to_string(),
        Ok(code) => trf(
            "l'installateur s'est arrêté (code {})",
            &[&code.map_or_else(|| "?".to_string(), |c| c.to_string())],
        ),
    };
    clean();
    reason
}

fn run(path: &Path, autostart: bool) -> Result<Option<i32>, String> {
    // Le choix actuel du démarrage avec Windows est gardé.
    let tasks = if autostart {
        "/TASKS=demarrage"
    } else {
        "/TASKS="
    };
    Command::new(path)
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/RELANCER",
            tasks,
        ])
        .status()
        .map(|status| status.code())
        .map_err(|e| e.to_string())
}

fn check(bytes: &[u8], installer: &Installer) -> Result<(), String> {
    if bytes.len() as u64 != installer.size || sha256(bytes) != Some(installer.sha256) {
        return Err(tr("le fichier reçu ne correspond pas à la publication").to_string());
    }
    Ok(())
}

fn sha256(bytes: &[u8]) -> Option<[u8; 32]> {
    use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
    let mut hash = [0; 32];
    // SAFETY: algorithme prédéfini de Windows, tampons vivants pendant l'appel.
    let status = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash) };
    status.is_ok().then_some(hash)
}

fn download(installer: &Installer) -> Result<Vec<u8>, String> {
    use windows::Foundation::Uri;
    use windows::Storage::Streams::DataReader;
    use windows::Web::Http::HttpClient;
    use windows::core::HSTRING;
    let fetch = || -> windows::core::Result<Vec<u8>> {
        let client = HttpClient::new()?;
        client
            .DefaultRequestHeaders()?
            .UserAgent()?
            .TryParseAdd(&HSTRING::from(USER_AGENT))?;
        let uri = Uri::CreateUri(&HSTRING::from(&installer.url))?;
        let buffer = client.GetBufferAsync(&uri)?.join()?;
        let mut bytes = vec![0; buffer.Length()? as usize];
        DataReader::FromBuffer(&buffer)?.ReadBytes(&mut bytes)?;
        Ok(bytes)
    };
    fetch().map_err(|e| e.message().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installer(bytes: &[u8]) -> Installer {
        Installer {
            name: "essai.exe".into(),
            url: String::new(),
            size: bytes.len() as u64,
            sha256: sha256(bytes).unwrap(),
        }
    }

    #[test]
    fn the_hash_is_a_real_sha256() {
        // Vecteur du NIST pour « abc ».
        let hex: String = sha256(b"abc")
            .unwrap()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn only_the_announced_file_is_accepted() {
        let good = installer(b"installateur");
        assert!(check(b"installateur", &good).is_ok());
        assert!(check(b"installateuR", &good).is_err());
        assert!(check(b"installateur ", &good).is_err());
        assert!(check(b"", &good).is_err());
    }

    #[test]
    fn only_the_installed_app_updates_itself() {
        let local = Path::new(r"C:\Profils\essai\AppData\Local");
        let at = |p: &str| is_installed_at(Path::new(p), local);
        assert!(at(
            r"C:\Profils\essai\AppData\Local\Programs\momentum-ctl-win\momentum-winui.exe"
        ));
        assert!(at(
            r"c:\profils\essai\appdata\local\programs\Momentum-ctl-win\momentum-winui.exe"
        ));
        assert!(!at(r"D:\Portable\momentum-winui.exe"));
        assert!(!at(
            r"C:\Profils\essai\AppData\Local\Programs\momentum-ctl-win.ancien\momentum-winui.exe"
        ));
    }

    /// Téléchargement réel : `cargo test -p momentum-winui -- --ignored`.
    #[test]
    #[ignore = "réseau"]
    fn the_published_installer_passes_the_check() {
        let body = crate::desktop::fetch_latest_release().expect("API GitHub");
        let release = momentum_core::update_check::parse_latest(&body).expect("publication");
        let installer = release.installer.expect("installateur annoncé");
        let bytes = download(&installer).expect("téléchargement");
        check(&bytes, &installer).expect("empreinte");
    }
}
