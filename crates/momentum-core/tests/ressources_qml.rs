//! Relectures périodiques des interfaces QML : aucune ne doit travailler
//! pour une fenêtre cachée ou un widget replié, et le widget Plasma ne relit
//! pas ses scènes à chaque événement du service.

use std::path::Path;

const KDE: &str = "frontends/kirigami/qml/Main.qml";
const PLASMA: &str = "plasma/org.openheadset.control.plasmoid/contents/ui/main.qml";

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

/// Casque éteint, le service publie trois événements toutes les 5 s : ils
/// demandent une seule lecture de l'état, jamais celle des scènes (deux
/// fichiers relus par le service).
#[test]
fn un_evenement_du_service_ne_relit_pas_les_scenes_du_widget() {
    let texte = lire(PLASMA);
    let evenement = bloc(&texte, "function dbusEvent(json)");
    // `start` ne repousse pas une lecture déjà prévue, `restart` si.
    assert!(evenement.contains("regroupement.start()"), "{evenement}");
    assert!(!evenement.contains("refresh"), "{evenement}");
    let regroupement = texte.find("id: regroupement").expect("regroupement");
    let suite = &texte[regroupement..regroupement + 200];
    assert!(suite.contains("root.refreshSnapshot()"), "{suite}");
    assert!(!bloc(&texte, "function refreshSnapshot()").contains("\"Scenes\""));
    assert!(bloc(&texte, "function refreshScenes()").contains("\"Scenes\""));
}

/// Dictionnaire du widget : un texte traduit n'est jamais montré sans passer
/// par `root.t`.
#[test]
fn le_widget_traduit_chaque_texte_de_son_dictionnaire() {
    let texte = lire(PLASMA);
    let dictionnaire = bloc(&texte, "readonly property var anglais:");
    let reste = texte.replace(dictionnaire, "");
    let cles: Vec<&str> = dictionnaire
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split_once("\": \""))
        .map(|(cle, _)| cle)
        .collect();
    assert!(cles.len() > 30, "{} clés lues", cles.len());
    let mut fautes = Vec::new();
    for cle in cles {
        let motif = format!("\"{cle}\"");
        for (i, _) in reste.match_indices(&motif) {
            if !reste[..i].ends_with("root.t(") {
                fautes.push(cle);
            }
        }
    }
    assert!(fautes.is_empty(), "textes non traduits : {fautes:?}");
}
