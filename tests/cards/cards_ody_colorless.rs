//! Behaviour tests for the colourless Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Catalyst Stone: your flashback costs {2} less, theirs {2} more; other
/// spells aren't touched.
#[test]
fn catalyst_stone_changes_flashback_costs() {
    let s = |who: PlayerId, mana: u32| {
        Scenario::new()
            .active_player(who)
            .battlefield(P0, &[CATALYST_STONE])
            .graveyard(who, &[FIREBOLT])
            .mana(who, ManaType::Red, mana)
            .build()
    };
    let go = |s: GameState, who: PlayerId| {
        let card = s.find_in_graveyard(who, &FIREBOLT).unwrap();
        let flashback = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        cast_from(&s, who, card, vec![Target::Player(P1)], flashback).is_ok()
    };
    assert!(go(s(P0, 3), P0) && !go(s(P0, 2), P0));
    assert!(!go(s(P1, 6), P1));
    assert!(go(s(P1, 7), P1));
}

/// Charmed Pendant: a mana for each colored symbol of the milled card, by an
/// ability that uses the stack.
#[test]
fn charmed_pendant_reads_the_milled_cards_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARMED_PENDANT])
        .library(P0, &[SERRA_ANGEL, SHOCK])
        .build();
    let it = s.find_on_battlefield(P0, &CHARMED_PENDANT).unwrap();
    let s = activate(&s, P0, it, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Junk Golem: a counter a turn, or it goes.
#[test]
fn junk_golem_pays_with_a_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[JUNK_GOLEM])
        .counters(P0, &JUNK_GOLEM, CounterKind::PlusOnePlusOne, 3)
        .unknown_library(P0, 3)
        .build();
    let golem = s.find_on_battlefield(P0, &JUNK_GOLEM).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let kept = option(&s, P0, 0);
    assert_eq!(kept.power(golem), Some(2));
    let gone = option(&s, P0, 1);
    assert!(gone.find_in_graveyard(P0, &JUNK_GOLEM).is_some());
}

/// Tarnished Citadel: 3 damage with a color, none with colorless.
#[test]
fn tarnished_citadel_hurts_for_color() {
    let s = Scenario::new()
        .battlefield(P0, &[TARNISHED_CITADEL])
        .build();
    let land = s.find_on_battlefield(P0, &TARNISHED_CITADEL).unwrap();
    let s = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}
