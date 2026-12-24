//! Avatar: The Last Airbender Eternal (TLE) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn mechanical_glider_attaches_as_it_enters_and_gives_flying() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MECHANICAL_GLIDER])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &BEAR_CUB))],
    };
    let s = play(&s, P0, &MECHANICAL_GLIDER, vec![]);
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(!s.has_keyword(lions, Keyword::Flying));
    // Equip {2} moves it.
    let s = use_ability(
        &s,
        P0,
        &MECHANICAL_GLIDER,
        "Equip",
        vec![Target::Object(lions)],
    );
    let s = resolve_top(&s.unwrap());
    assert!(s.has_keyword(lions, Keyword::Flying));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}
