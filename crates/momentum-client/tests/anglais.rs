//! Interface en anglais : les messages montrés dans les bandeaux suivent la
//! langue. Un seul essai dans ce fichier, car la langue vaut pour tout le
//! processus.

use momentum_client::tracker::Tracker;
use momentum_client::{Event, Outcome, Snapshot};
use momentum_core::device::write_block;
use momentum_core::i18n::{Lang, set_language};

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
