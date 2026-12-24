//! Behaviour tests for the black Stronghold (STH) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Skeleton Scavengers: regenerating costs {1} for each +1/+1 counter on
/// it, and each time it regenerates that way it gets another.
#[test]
fn skeleton_scavengers_grow() {
    let s = Scenario::new()
        .hand(P0, &[SKELETON_SCAVENGERS, SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKELETON_SCAVENGERS,
        vec![],
        Payment::from_pool(),
    ));
    let bones = s.find_on_battlefield(P0, &SKELETON_SCAVENGERS).unwrap();
    let i = ability_index(&s, bones, "Regenerate");
    let mana = |s: &GameState| s.player(P0).mana_pool.units.len();
    let regenerate = |s: &GameState| {
        resolve_top(&activate(s, P0, bones, i, vec![], Payment::from_pool()).unwrap())
    };
    let before = mana(&s);
    let s = regenerate(&s);
    assert_eq!(mana(&s), before - 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bones)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bones), Some(1));
    let s = resolve_top(&s);
    assert_eq!(s.power(bones), Some(2));
    let before = mana(&s);
    let s = regenerate(&s);
    assert_eq!(mana(&s), before - 2);
}

/// Cannibalize: which creature is exiled is chosen on resolution.
#[test]
fn cannibalize_exiles_one_and_grows_the_other() {
    let s = Scenario::new()
        .hand(P0, &[CANNIBALIZE])
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let on = |a, b| {
        let targets = vec![Target::Object(a), Target::Object(b)];
        try_cast(&s, P0, &CANNIBALIZE, targets, Payment::from_pool())
    };
    assert!(on(giant, lions).is_err());
    let s = choose(&resolve_top(&on(giant, bears).unwrap()), P0, vec![giant]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(s.power(bears), Some(4));
}

/// "The other" gets the counters even if it's no longer a creature once the
/// first is exiled (a God whose devotion drops below five).
#[test]
fn cannibalize_grows_a_god_that_is_no_creature_any_more() {
    let s = Scenario::new()
        .hand(P0, &[CANNIBALIZE])
        .mana(P0, ManaType::Black, 2)
        .battlefield(P1, &[HELIOD_GOD_OF_THE_SUN, SERRA_ANGEL, SERRA_ANGEL])
        .build();
    let god = s.find_on_battlefield(P1, &HELIOD_GOD_OF_THE_SUN).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let both = vec![Target::Object(god), Target::Object(angel)];
    let s = cast(&s, P0, &CANNIBALIZE, both, Payment::from_pool());
    let s = choose(&resolve_top(&s), P0, vec![angel]);
    let god = s.object(god).unwrap();
    assert_eq!(god.counter(&CounterKind::PlusOnePlusOne), 2);
}

/// Crovax the Cursed: a creature sacrificed, itself included, for a counter;
/// otherwise one is lost.
#[test]
fn crovax_feeds_or_shrinks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[CROVAX_THE_CURSED, GRIZZLY_BEARS])
        .counters(P0, &CROVAX_THE_CURSED, CounterKind::PlusOnePlusOne, 4)
        .unknown_library(P0, 3)
        .build();
    let (crovax, bears) = (s.battlefield[0], s.battlefield[1]);
    let s = resolve_top(&to_upkeep_trigger(&s));
    assert_eq!(choose(&s, P0, vec![bears]).power(crovax), Some(5));
    assert_eq!(choose(&s, P0, vec![]).power(crovax), Some(3));
    assert!(choose(&s, P0, vec![crovax]).object(crovax).is_none());
}

/// Tortured Existence: the card discarded can't be the one returned.
#[test]
fn tortured_existence_swaps_creature_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TORTURED_EXISTENCE])
        .hand(P0, &[HILL_GIANT, SHOCK])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let swap = |discard, target| {
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(discard)],
            ..Payment::from_pool()
        };
        let on = vec![Target::Object(target)];
        activate(&s, P0, s.battlefield[0], 0, on, payment)
    };
    let bears = s.player(P0).graveyard[0];
    assert!(swap(hand(&SHOCK), bears).is_err());
    assert!(swap(hand(&HILL_GIANT), hand(&HILL_GIANT)).is_err());
    let s = resolve_top(&swap(hand(&HILL_GIANT), bears).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}
