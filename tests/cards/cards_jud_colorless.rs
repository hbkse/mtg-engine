//! Behaviour tests for the land Judgment (JUD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Krosan Verge: one Forest card and one Plains card, a land that's both
/// being either.
#[test]
fn krosan_verge_finds_a_forest_and_a_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[KROSAN_VERGE])
        .library(P0, &[FOREST, PLAINS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let it = s.find_on_battlefield(P0, &KROSAN_VERGE).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let i = ability_index(&s, it, "Search your library");
    let s = resolve_top(&activate(&s, P0, it, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![forest, plains]);
    assert!(s.pending.is_none());
    let tapped = ObjectFilter::permanent().tapped(true);
    assert_eq!(s.objects_matching(&tapped, P0, None).len(), 2);
}

/// Riftstone Portal: from the graveyard, for lands you control.
#[test]
fn riftstone_portal_works_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, RIFTSTONE_PORTAL])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert_eq!(s.abilities_of(island).len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .graveyard(P0, &[RIFTSTONE_PORTAL])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = activate_for_mana(&s, P0, island, 1, Payment::default(), ManaType::White);
    assert_eq!(s.unwrap().player(P0).mana_pool.total(), 1);
}
