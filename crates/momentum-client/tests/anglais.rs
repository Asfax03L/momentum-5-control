//! Interface en anglais : les messages montrés à l'utilisateur suivent la
//! langue. Elle vaut pour tout le processus : tous les essais de ce fichier
//! sont en anglais.

use std::time::Duration;

use momentum_client::tracker::Tracker;
use momentum_client::{Event, Outcome, Snapshot};
use momentum_core::device::{HeadsetState, NoiseState, check_name, write_block};
use momentum_core::hotkeys::parse_config;
use momentum_core::i18n::{Lang, set_language};
use momentum_core::presets::parse_gains_db;
use momentum_core::scene_capture::update_scene_text;
use momentum_core::scene_editor::SceneEditor;
use momentum_core::scenes::Scene;
use momentum_core::transport::TransportError;
use momentum_core::tray_menu::{MenuContext, tray_menu};
use momentum_core::ui::{describe_noise, mode_label};

/// Un message traduit peut recevoir une valeur restée en français : un accent
/// suffit à la trahir.
#[test]
fn values_inside_translated_messages_are_translated_too() {
    set_language(Lang::En);
    let mut texts = Vec::new();
    for name in ["", "un nom beaucoup trop long", "\u{e9}", " x"] {
        texts.push(check_name(name).unwrap_err().to_string());
    }
    texts.push(parse_gains_db("x", 1, -60, 60).unwrap_err());
    texts.extend(parse_config("sans signe").1);

    let light = NoiseState {
        anc_enabled: true,
        level: 25,
        ..NoiseState::default()
    };
    texts.push(mode_label(light.mode()));
    texts.push(describe_noise(&light));
    let state = HeadsetState {
        noise: light,
        ..HeadsetState::default()
    };
    texts.push(format!(
        "{:?}",
        tray_menu(Some(&state), &MenuContext::default())
    ));

    let invalid = "[A]\ninconnu = 1\n".to_string();
    let scene = Scene {
        name: "A".into(),
        level: Some(10),
        ..Scene::default()
    };
    let refused = |text: &str| update_scene_text(text, &scene, false).unwrap_err();
    texts.push(refused(&invalid).to_string());
    texts.push(refused("[A]\nniveau = 5\n").to_string());
    let mut editor = SceneEditor::load(Some(invalid), Vec::new());
    texts.push(editor.problem().unwrap());
    editor = SceneEditor::load(None, Vec::new());
    editor.new_scene();
    texts.extend(editor.names());

    // Cause d'une connexion perdue, telle qu'affichée dans le bandeau.
    texts.extend([
        TransportError::Os {
            context: "\u{e9}criture dans le DataWriter",
            hresult: 0,
            message: "x".into(),
        }
        .to_string(),
        TransportError::Deadline {
            context: "\u{e9}num\u{e9}ration des appareils appair\u{e9}s",
            timeout: Duration::from_secs(5),
        }
        .to_string(),
        TransportError::Bluetooth {
            context: "connexion \u{e0} BlueZ",
            message: "x".into(),
        }
        .to_string(),
    ]);

    // Raison fixe donnée par un service resté en français.
    let closed = "connexion ferm\u{e9}e par le casque";
    let mut snapshot = Snapshot::default();
    snapshot.apply(&Event::Lost(closed.into()));
    texts.extend(snapshot.problem);
    texts.push(Outcome::Unknown(closed.into()).describe_localized());

    // Sans accent, l'oubli ne se verrait pas plus bas : texte attendu.
    assert_eq!(texts[0], "name refused: empty name");
    assert!(
        texts.iter().any(|t| t.starts_with("invalid scenes.txt: ")),
        "{texts:?}"
    );
    for text in &texts {
        let french = text.chars().any(|c| c.is_alphabetic() && !c.is_ascii()) || text.contains('«');
        assert!(!french, "{text}");
    }
}

#[test]
fn banners_follow_the_language_but_not_the_documented_outcome() {
    set_language(Lang::En);
    let problem = |event: Event| {
        let mut snapshot = Snapshot::default();
        snapshot.apply(&event);
        snapshot.problem.unwrap()
    };
    let reason = || "x".to_string();
    assert_eq!(problem(Event::NotFound(reason())), "Headset not found: x");
    assert_eq!(problem(Event::Lost(reason())), "Connection lost: x");
    assert_eq!(problem(Event::Refused(reason())), "Setting refused: x");

    let mut tracker = Tracker::default();
    tracker.sent();
    assert_eq!(tracker.rejected("x"), "refused: x");
    tracker.sent();
    assert_eq!(tracker.submitted(1), None);
    assert_eq!(
        tracker.done(1, &Outcome::NotApplied(reason())).unwrap(),
        "not applied: x"
    );
    assert_eq!(
        write_block("ACCENTUM", None).unwrap(),
        "model “ACCENTUM” not validated"
    );

    // `resultat` de `ctl --json` : texte documenté, le même partout.
    assert_eq!(Outcome::Acknowledged.describe(), "accepté par le casque");
}
