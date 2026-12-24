//! Behaviour tests for the white The Dark (DRK) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn preacher_takes_the_creature_an_opponent_offers() {
    let s = Scenario::new()
        .battlefield(P0, &[PREACHER])
        .battlefield(P1, &[CRAW_WURM, SAVANNAH_LIONS])
        .build();
    let s = use_ability(&s, P0, &PREACHER, "gain control", vec![]).unwrap();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&choose_offered(&s, P1, Target::Object(lions)));
    assert_eq!(s.object(lions).unwrap().controller, P0);
}

#[test]
fn martyrs_cry_draws_for_each_controller() {
    let s = Scenario::new()
        .hand(P0, &[MARTYRS_CRY])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL, WHITE_KNIGHT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &MARTYRS_CRY, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 2));
    assert_eq!(s.permanents().count(), 1);
}

#[test]
fn fire_and_brimstone_needs_a_player_who_attacked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[FIRE_AND_BRIMSTONE])
        .battlefield(P1, &[PLAINS; 5])
        .build();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    let s = act(&s, GameAction::pass(P0));
    let burn = |p| {
        let target = vec![Target::Player(p)];
        try_cast(&s, P1, &FIRE_AND_BRIMSTONE, target, Payment::tap(&plains))
    };
    assert!(burn(P1).is_err());
    let s = resolve_top(&burn(P0).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

#[test]
fn blood_of_the_martyr_may_take_a_creatures_damage() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_OF_THE_MARTYR, SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_OF_THE_MARTYR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let taken = option(&s, P0, 1);
    assert_eq!(taken.player(P0).life, 18);
    assert!(taken.object(bears).is_some());
    let left = option(&s, P0, 0);
    assert_eq!(left.player(P0).life, 20);
    assert!(left.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}
