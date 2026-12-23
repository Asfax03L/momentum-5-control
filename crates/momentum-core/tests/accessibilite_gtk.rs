//! Client GNOME, qui ne se compile que sous Linux : contrôle de son texte.
//! L'écoute au lecteur d'écran reste à faire à la main.

const APP: &str = include_str!("../../../frontends/gtk/src/app.rs");
const PAGES: &str = include_str!("../../../frontends/gtk/src/pages.rs");
const PANEL: &str = include_str!("../../../frontends/gtk/src/panel.rs");
const SCENES: &str = include_str!("../../../frontends/gtk/src/scene_panel.rs");

fn named(source: &str, widget: &str) -> bool {
    // Sans les blancs : rustfmt coupe la ligne selon sa longueur.
    let compact: String = source.split_whitespace().collect();
    compact.contains(&format!(
        "{widget}.update_property(&[gtk::accessible::Property::Label("
    ))
}

#[test]
fn every_slider_and_arrow_has_an_accessible_name() {
    for (file, source) in [("app", APP), ("pages", PAGES), ("panel", PANEL)] {
        for (before, _) in source.match_indices(" = gtk::Scale::with_range") {
            let name = source[..before].rsplit(' ').next().unwrap();
            assert!(
                named(source, name),
                "{file}.rs : curseur « {name} » sans nom"
            );
        }
    }
    for arrow in ["up", "down"] {
        assert!(named(SCENES, arrow), "flèche « {arrow} » sans nom");
    }
}

#[test]
fn equalizer_bands_show_their_frequency() {
    assert!(PAGES.contains("band_label("));
}
