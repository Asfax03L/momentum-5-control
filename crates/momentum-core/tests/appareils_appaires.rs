//! Bouton « Connecter » / « Déconnecter » des appareils appairés : le sens de
//! la demande ne dépend jamais du libellé affiché, qui change avec la langue.

use std::path::Path;
use std::process::Command;

use momentum_core::viewmodel::connection_row;

const SCENARIO: &str = "OPENHEADSET_SCENARIO_APPAREILS_TEST";

#[test]
fn sens_de_la_demande_témoin() {
    // Lancé seulement par l'essai suivant, avec sa langue.
    let Ok(libelle) = std::env::var(SCENARIO) else {
        return;
    };
    let absent = connection_row("Tablette", false, false, true);
    assert_eq!(absent.action, libelle);
    assert!(absent.connect, "un appareil non connecté se connecte");
    assert!(!connection_row("Téléphone", true, false, true).connect);
    // Ce PC pilote le casque : toujours connecté, quel que soit l'état lu.
    assert!(!connection_row("Ce PC", false, true, true).connect);
}

/// La langue est fixée une fois par processus : un processus par langue.
#[test]
fn le_sens_de_la_demande_ne_dépend_pas_de_la_langue() {
    for (langue, libelle) in [("fr", "Connecter"), ("en", "Connect")] {
        let sortie = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "sens_de_la_demande_témoin"])
            .env(SCENARIO, libelle)
            .env("OPENHEADSET_LANG", langue)
            .output()
            .expect("lancer le processus témoin");
        assert!(sortie.status.success(), "{langue} : {sortie:?}");
        // Un filtre incorrect de libtest réussirait avec zéro essai.
        assert!(String::from_utf8_lossy(&sortie.stdout).contains("1 passed"));
    }
}

#[test]
fn aucune_interface_ne_compare_le_libellé_affiché() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut fautes = Vec::new();
    for fichier in [
        "frontends/gtk/src/pages.rs",
        "frontends/kirigami/src/bridge.rs",
        "frontends/kirigami/qml/Main.qml",
        "frontends/winui/src/app.rs",
    ] {
        let texte = std::fs::read_to_string(racine.join(fichier)).expect(fichier);
        for (i, ligne) in texte.lines().enumerate() {
            if ligne.contains("==")
                && (ligne.contains("\"Connecter\"") || ligne.contains("\"Déconnecter\""))
            {
                fautes.push(format!("{fichier}:{} : {}", i + 1, ligne.trim()));
            }
        }
    }
    assert!(
        fautes.is_empty(),
        "libellé affiché comparé :\n{}",
        fautes.join("\n")
    );
}
