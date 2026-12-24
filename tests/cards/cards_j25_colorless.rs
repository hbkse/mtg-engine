//! Foundations Jumpstart, colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Shardless Outlander -------------------------------------------------------

/// "Basic landcycling {2}"
#[test]
fn shardless_outlander_finds_a_basic_land() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SHARDLESS_OUTLANDER])
            .library(P0, &[GRIZZLY_BEARS, FOREST, SPAWNING_BED]),
        P0,
    )
    .build();
    let s = resolve_top(&cycle(&s, P0, &SHARDLESS_OUTLANDER));
    assert!(s.find_in_graveyard(P0, &SHARDLESS_OUTLANDER).is_some());
    let pick = |card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, card).unwrap()],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&SPAWNING_BED).is_err(), "no basic land");
    let s = pick(&FOREST).unwrap();
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Starnheim Memento ---------------------------------------------------------

/// "{1}{W}, {T}: Target creature gets +1/+1 and gains flying until end of
/// turn. Activate only as a sorcery."
#[test]
fn starnheim_memento_lifts_a_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[STARNHEIM_MEMENTO, GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lift = |s: &GameState| {
        use_ability(
            s,
            P0,
            &STARNHEIM_MEMENTO,
            "gains flying",
            vec![Target::Object(bears)],
        )
    };
    let on_the_stack = lift(&s).unwrap();
    assert!(lift(&on_the_stack).is_err());
    let s = resolve_top(&on_the_stack);
    assert!(s.object(bf(&s, P0, &STARNHEIM_MEMENTO)).unwrap().tapped);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let next = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(pt(&next, bears), (2, 2));
    assert!(!next.has_keyword(bears, Keyword::Flying));
}
