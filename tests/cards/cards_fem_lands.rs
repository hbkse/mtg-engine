//! Behaviour tests for the land Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn rainbow_vale_goes_to_the_opponent_after_it_is_used() {
    let s = Scenario::new().battlefield(P0, &[RAINBOW_VALE]).build();
    let vale = bf(&s, P0, &RAINBOW_VALE);
    assert_eq!(through_end_step(&s).object(vale).unwrap().controller, P0);
    let s = activate_for_mana(&s, P0, vale, 0, Payment::default(), ManaType::Red).unwrap();
    let s = through_end_step(&s);
    let o = s.object(vale).unwrap();
    assert_eq!((o.controller, o.tapped), (P1, true));
}
