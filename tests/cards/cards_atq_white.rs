//! Behaviour tests for the white Antiquities (ATQ) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// "Can't be blocked by artifact creatures", no damage from artifact
/// sources, and not the target of their abilities.
#[test]
fn artifact_ward_wards_off_artifacts() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[TRISKELION, ICY_MANIPULATOR])
        .counters(P1, &TRISKELION, CounterKind::PlusOnePlusOne, 3)
        .attached(P0, &ARTIFACT_WARD, P0, &GRIZZLY_BEARS)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
    for (card, text) in [
        (TRISKELION, "Remove a +1/+1"),
        (ICY_MANIPULATOR, "Tap target"),
    ] {
        let source = bf(&s, P1, &card);
        let i = ability_index(&s, source, text);
        assert!(activate(&s, P1, source, i, bears.clone(), Payment::from_pool()).is_err());
    }
}
