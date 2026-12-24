//! Behaviour tests for the colorless Bloomburrow (BLB) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Index (into `abilities_of`) of the source's first activated ability.
fn activated_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("no activated ability")
}

/// Fountainport Bell: "When this artifact enters, you may search your
/// library for a basic land card, reveal it, then shuffle and put that card
/// on top."
#[test]
fn fountainport_bell_puts_a_basic_land_on_top() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_some());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let island = s.player(P0).library[2];
    let s = choose(&s, P0, vec![island]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(ISLAND));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Fountainport Bell: "{1}, Sacrifice this artifact: Draw a card."
#[test]
fn fountainport_bell_sacrifices_to_draw() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[ISLAND])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let index = activated_index(&s, bell);
    let s = activate(&s, P0, bell, index, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none(),
        "sacrificed as a cost"
    );
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
}
