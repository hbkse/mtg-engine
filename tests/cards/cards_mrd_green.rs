//! Behaviour tests for the green Mirrodin (MRD) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tooth_and_nail(modes: Vec<usize>) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TOOTH_AND_NAIL])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Green, 9)
        .build();
    let card = s.find_in_hand(P0, &TOOTH_AND_NAIL).unwrap();
    let cast = GameAction::cast(P0, card).payment(Payment::from_pool());
    let cast = match modes.as_slice() {
        [one] => cast.mode(Some(*one)),
        _ => cast.modes(modes),
    };
    act(&s, cast.build())
}

#[test]
fn tooth_and_nail_entwined_puts_the_creatures_found_onto_the_battlefield() {
    assert_eq!(tooth_and_nail(vec![0]).player(P0).mana_pool.units.len(), 2);
    let s = tooth_and_nail(vec![0, 1]);
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    let found: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, found);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = choose(&s, P0, s.player(P0).hand.clone());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}
