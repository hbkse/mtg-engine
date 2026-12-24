//! Behaviour tests for the green cards of Conspiracy (CNS): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

/// Predator's Howl: one Wolf, or three if a creature died this turn.
#[test]
fn predators_howl_makes_three_wolves_with_morbid() {
    for (died, wolves) in [(false, 1), (true, 3)] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[PREDATORS_HOWL])
            .creature_died_this_turn(died)
            .build();
        let s = play(&s, P0, &PREDATORS_HOWL, vec![]);
        let made = all_named(&s, P0, "Wolf");
        assert_eq!(made.len(), wolves);
        assert_eq!(pt(&s, made[0]), (2, 2));
    }
}

/// Realm Seekers: a counter for each card in all players' hands as it
/// enters; each counter removed searches for a land card.
#[test]
fn realm_seekers_counts_every_hand_and_finds_a_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REALM_SEEKERS, SHOCK])
        .hand(P1, &[SHOCK, FOREST, HILL_GIANT])
        .library(P0, &[HILL_GIANT, FOREST, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &REALM_SEEKERS, vec![]);
    let seekers = bf(&s, P0, &REALM_SEEKERS);
    assert_eq!(plus(&s, seekers), 4, "it isn't in a hand any more");
    let s = use_ability(&s, P0, &REALM_SEEKERS, "Search", vec![]).unwrap();
    assert_eq!(plus(&s, seekers), 3);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let not_a_land = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giant],
    };
    assert!(apply(&s, not_a_land, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ruling: put onto the battlefield from a hand, it counts itself.
#[test]
fn realm_seekers_from_the_hand_counts_itself() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REALM_SEEKERS, SHOCK])
        .battlefield(P0, &[ELVISH_PIPER])
        .build();
    let card = s.find_in_hand(P0, &REALM_SEEKERS).unwrap();
    let s = resolve_top(&use_ability(&s, P0, &ELVISH_PIPER, "", vec![]).unwrap());
    let s = choose(&s, P0, vec![card]);
    assert_eq!(plus(&s, bf(&s, P0, &REALM_SEEKERS)), 2);
}

/// Selvala's Charge: an Elephant for each nonland card revealed, then each
/// player draws.
#[test]
fn selvalas_charge_makes_elephants() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SELVALAS_CHARGE])
        .library(P0, &[GRIZZLY_BEARS])
        .library(P1, &[SHOCK])
        .build();
    let s = play(&s, P0, &SELVALAS_CHARGE, vec![]);
    let elephants = all_named(&s, P0, "Elephant");
    assert_eq!(elephants.len(), 2);
    assert_eq!(pt(&s, elephants[0]), (3, 3));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

fn enforcer_entering(mine: OracleId, theirs: OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SELVALAS_ENFORCER, SHOCK])
        .library(P0, &[mine])
        .library(P1, &[theirs])
        .build();
    play(&s, P0, &SELVALAS_ENFORCER, vec![])
}

/// Selvala's Enforcer: a +1/+1 counter for each nonland card revealed.
#[test]
fn selvalas_enforcer_gets_a_counter_for_each_nonland_card() {
    for (theirs, counters) in [(HILL_GIANT, 2), (FOREST, 1)] {
        let s = resolve_top(&enforcer_entering(GRIZZLY_BEARS, theirs));
        assert_eq!(plus(&s, bf(&s, P0, &SELVALAS_ENFORCER)), counters);
        assert_eq!(s.player(P1).hand.len(), 1);
    }
}

/// Ruling: if it left first, the cards are still revealed and drawn.
#[test]
fn selvalas_enforcer_gone_still_draws() {
    let s = enforcer_entering(GRIZZLY_BEARS, HILL_GIANT);
    let enforcer = bf(&s, P0, &SELVALAS_ENFORCER);
    let s = play(&s, P0, &SHOCK, vec![obj(enforcer)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SELVALAS_ENFORCER).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}
