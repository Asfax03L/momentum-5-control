//! Vérifie le choix de langue à chaque nouveau démarrage, dans un profil témoin.

use momentum_core::i18n::{Lang, language, load_pref, store_pref};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SCENARIO: &str = "OPENHEADSET_SCENARIO_LANGUE_TEST";

#[test]
fn demarrage_témoin() {
    let Ok(etape) = std::env::var(SCENARIO) else {
        return;
    };
    match etape.as_str() {
        "systeme" => {
            #[cfg(windows)]
            let attendu = {
                // SAFETY: lecture de la langue d'affichage du compte Windows.
                let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
                if id & 0x3FF == 0x0C {
                    Lang::Fr
                } else {
                    Lang::En
                }
            };
            #[cfg(not(windows))]
            let attendu = Lang::Fr;
            assert_eq!(language(), attendu);
        }
        "locale-anglaise" => assert_eq!(language(), Lang::En),
        "enregistrer" => {
            assert_eq!(language(), Lang::Fr);
            store_pref(Some(Lang::En)).expect("écrire la préférence dans le profil témoin");
            assert_eq!(
                language(),
                Lang::Fr,
                "la langue change au prochain lancement"
            );
        }
        "relire" => {
            assert_eq!(load_pref(), Some(Lang::En));
            assert_eq!(language(), Lang::En);
        }
        "forcer" => {
            assert_eq!(load_pref(), Some(Lang::En));
            assert_eq!(language(), Lang::Fr);
            store_pref(None).expect("rétablir la langue du système dans le profil témoin");
        }
        "automatique" => {
            assert_eq!(load_pref(), None);
            assert_eq!(language(), Lang::Fr);
        }
        _ => panic!("scénario inconnu : {etape}"),
    }
}

#[test]
fn langue_détectée_et_conservée_après_relance() {
    let instant = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let profil = std::env::temp_dir().join(format!(
        "openheadset-langue-{}-{}",
        std::process::id(),
        instant.as_nanos()
    ));
    std::fs::create_dir(&profil).expect("créer un profil témoin");
    for (etape, locale, surcharge) in [
        ("systeme", None, None),
        ("locale-anglaise", Some("en_GB.UTF-8"), None),
        ("enregistrer", Some("fr_CA.UTF-8"), None),
        ("relire", Some("fr_CA.UTF-8"), None),
        ("forcer", Some("en_GB.UTF-8"), Some("fr")),
        ("automatique", Some("fr_CA.UTF-8"), None),
    ] {
        let mut commande = Command::new(std::env::current_exe().unwrap());
        commande
            .args(["--exact", "demarrage_témoin"])
            .env(SCENARIO, etape)
            .env("LOCALAPPDATA", &profil)
            .env("XDG_DATA_HOME", &profil)
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env_remove("LANG")
            .env_remove("OPENHEADSET_LANG");
        if let Some(locale) = locale {
            commande.env("LC_MESSAGES", locale);
        }
        if let Some(surcharge) = surcharge {
            commande.env("OPENHEADSET_LANG", surcharge);
        }
        let sortie = commande.output().expect("lancer le processus témoin");
        assert!(sortie.status.success(), "{etape} : {:?}", sortie);
        // Un filtre incorrect de libtest réussirait avec zéro essai.
        assert!(String::from_utf8_lossy(&sortie.stdout).contains("1 passed"));
    }
    std::fs::remove_dir_all(&profil).expect("supprimer le seul profil témoin");
}
