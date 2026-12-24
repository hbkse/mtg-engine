//! Behaviour tests for the colorless March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Bitterthorn, Nissa's Animus: a Phyrexian Germ carries it, and the
/// attack may fetch a tapped basic land.
#[test]
fn bitterthorn_makes_a_germ_and_fetches_a_basic_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BITTERTHORN_NISSAS_ANIMUS])
        .build();
    let s = resolve_stack(&play(&s, P0, &BITTERTHORN_NISSAS_ANIMUS, vec![]));
    let germ = s
        .find_on_battlefield_named(P0, "Phyrexian Germ Token")
        .unwrap();
    assert_eq!(pt(&s, germ), (1, 1));

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BITTERTHORN_NISSAS_ANIMUS, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = option(&s, P0, 1);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
}

/// Ichor Elixir: "{T}: Add {C}{C}."
#[test]
fn ichor_elixir_makes_two_colorless() {
    let s = Scenario::new().battlefield(P0, &[ICHOR_ELIXIR]).build();
    let id = bf(&s, P0, &ICHOR_ELIXIR);
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}
