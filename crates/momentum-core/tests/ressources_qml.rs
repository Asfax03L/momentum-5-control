//! Relectures périodiques des interfaces QML : aucune ne doit travailler
//! pour une fenêtre cachée ou un widget replié, et le widget Plasma ne relit
//! pas ses scènes à chaque événement du service.

use std::path::Path;

const KDE: &str = "frontends/kirigami/qml/Main.qml";

fn lire(fichier: &str) -> String {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(racine.join(fichier)).expect(fichier)
}

/// Bloc `{` … `}` qui suit la première occurrence de `motif` (accolades
/// équilibrées).
fn bloc<'a>(texte: &'a str, motif: &str) -> &'a str {
    let debut = texte.find(motif).expect(motif);
    let mut profondeur = 0usize;
    for (i, c) in texte[debut..].char_indices() {
        match c {
            '{' => profondeur += 1,
            '}' => {
                profondeur -= 1;
                if profondeur == 0 {
                    return &texte[debut..=debut + i];
                }
            }
            _ => {}
        }
    }
    panic!("bloc non fermé : {motif}");
}

/// `visible` d'un élément QML reste vrai dans une fenêtre cachée : seule la
/// fenêtre dit si la page est montrée.
#[test]
fn les_minuteries_kde_s_arretent_fenetre_cachee() {
    let texte = lire(KDE);
    let affichee =
        "readonly property bool affichee: root.visible && root.visibility !== Window.Minimized";
    let mut relectures = 0;
    for (debut, _) in texte.match_indices("Timer {") {
        let minuterie = bloc(&texte[debut..], "Timer {");
        if !["headset.reloadAudio(", "headset.reloadBattery("]
            .iter()
            .any(|appel| minuterie.contains(appel))
        {
            continue;
        }
        relectures += 1;
        let running = minuterie
            .lines()
            .find(|l| l.trim_start().starts_with("running:"))
            .expect("running");
        assert!(running.contains("root.affichee"), "{running}");
        // Relue aussitôt au retour de la fenêtre.
        assert!(minuterie.contains("triggeredOnStart: true"), "{minuterie}");
    }
    assert_eq!(relectures, 2);
    assert!(texte.contains(affichee));
}
