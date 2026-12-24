//! Behaviour tests for the colourless cards whose first printing in scope is in
//! Jumpstart (JMP): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Lightning-Core Excavator: "{5}, {T}, Sacrifice this creature: It deals 3
/// damage to any target."
#[test]
fn lightning_core_excavator_bolts_once() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_CORE_EXCAVATOR])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = use_ability(
        &s,
        P0,
        &LIGHTNING_CORE_EXCAVATOR,
        "3 damage",
        vec![Target::Player(P1)],
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &LIGHTNING_CORE_EXCAVATOR).is_some());
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}
