//! Behaviour tests for the Visions (VIS) land cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The upkeep of turn `turn`, from the end step before it.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// Undiscovered Paradise: once tapped for mana it returns to its owner's
/// hand in your next untap step; untapped, it stays.
#[test]
fn undiscovered_paradise_returns_as_you_untap() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDISCOVERED_PARADISE, UNDISCOVERED_PARADISE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lands = s.permanents_controlled_by(P0);
    let s = activate_for_mana(&s, P0, lands[0], 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let theirs = upkeep_of(&s, 2);
    assert!(theirs.object(lands[0]).is_some(), "not in their untap step");
    let s = upkeep_of(&s, 3);
    assert!(s.object(lands[0]).is_none() && s.object(lands[1]).is_some());
    assert!(s.find_in_hand(P0, &UNDISCOVERED_PARADISE).is_some());
}
