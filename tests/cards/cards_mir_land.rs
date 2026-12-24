//! Mirage (MIR): land cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// Turn `turn`'s upkeep, with its triggers on the stack.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

#[test]
fn teferis_isle_enters_tapped_and_phases() {
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_ISLE])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let s = play_land(&s, P0, &TEFERIS_ISLE);
    let id = s.find_on_battlefield(P0, &TEFERIS_ISLE).unwrap();
    assert!(s.object(id).unwrap().tapped);
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    let s = upkeep_of(&s, 5);
    // Phased in before the untap step untaps.
    assert!(!s.object(id).unwrap().tapped);
    let s = act(&s, GameAction::activate(P0, id, 2).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
}
