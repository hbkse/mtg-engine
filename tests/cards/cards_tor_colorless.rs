//! Behaviour tests for the colorless Torment (TOR) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cabal Coffers: every Swamp by subtype.
#[test]
fn cabal_coffers_counts_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[CABAL_COFFERS, SWAMP, SWAMP, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let it = s.find_on_battlefield(P0, &CABAL_COFFERS).unwrap();
    let s = activate(&s, P0, it, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Tainted Isle: colors only with a Swamp.
#[test]
fn tainted_isle_needs_a_swamp() {
    for (other, colors) in [(SWAMP, true), (ISLAND, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[TAINTED_ISLE, other])
            .build();
        let it = s.find_on_battlefield(P0, &TAINTED_ISLE).unwrap();
        let go = activate_for_mana(&s, P0, it, 1, Payment::default(), ManaType::Blue);
        assert_eq!(go.is_ok(), colors);
    }
}
