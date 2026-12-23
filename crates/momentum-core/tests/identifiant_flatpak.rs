//! Le bouton « Ouvrir » du widget Plasma lance le Flatpak publié : même
//! identifiant que le manifeste.

use std::path::Path;

#[test]
fn le_widget_lance_le_flatpak_du_manifeste() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lire = |fichier: &str| std::fs::read_to_string(racine.join(fichier)).expect(fichier);
    let manifeste = lire("packaging/flatpak/io.github.asfax03l.openheadset-control.yml");
    let publie = manifeste
        .lines()
        .find_map(|l| l.strip_prefix("id: "))
        .expect("identifiant du manifeste")
        .trim();
    let widget = lire("plasma/org.openheadset.control.plasmoid/contents/ui/main.qml");
    let lances: Vec<&str> = widget
        .split("flatpak run ")
        .skip(1)
        .filter_map(|suite| suite.split([';', ' ', '\'', '"']).next())
        .collect();
    assert_eq!(lances, [publie]);
}
