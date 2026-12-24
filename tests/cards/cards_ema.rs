//! Behaviour tests for the cards of Eternal Masters: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn mana_crypt_costs_three_life_on_a_lost_flip() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = at_upkeep_of(
            Scenario::new().seed(seed).battlefield(P0, &[MANA_CRYPT]),
            P0,
        );
        seen.insert(resolve_stack(&s).player(P0).life);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [17, 20]);
    let s = Scenario::new().battlefield(P0, &[MANA_CRYPT]).build();
    let s = activate(
        &s,
        P0,
        bf(&s, P0, &MANA_CRYPT),
        1,
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}
