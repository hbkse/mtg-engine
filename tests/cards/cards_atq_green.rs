//! Behaviour tests for the green Antiquities (ATQ) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn powerleech_watches_opponents() {
    let life = |owner: PlayerId| {
        let s = Scenario::new()
            .active_player(owner)
            .battlefield(P0, &[POWERLEECH])
            .battlefield(owner, &[SOL_RING])
            .build();
        let ring = s.find_on_battlefield(owner, &SOL_RING).unwrap();
        let s = activate_for_mana(&s, owner, ring, 0, Payment::default(), ManaType::Colorless);
        resolve_stack(&s.unwrap()).player(P0).life
    };
    assert_eq!(life(P1), 21);
    assert_eq!(life(P0), 20);
}

/// Noncreature artifacts lose their abilities and are creatures as big as
/// their mana value, until the end of the turn the enchantment leaves in.
#[test]
fn titanias_song_outlasts_itself_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TITANIAS_SONG])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P1, 3)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let animated = |s: &GameState| {
        let c = s.characteristics(ring).unwrap();
        let is = (s.power(ring), s.toughness(ring)) == (Some(1), Some(1));
        assert_eq!(is, c.has_type(CardType::Creature));
        assert_eq!(is, c.abilities.is_empty());
        assert!(c.has_type(CardType::Artifact));
        is
    };
    assert!(animated(&s));
    // It was a creature already.
    assert!(s.has_keyword(bf(&s, P1, &ORNITHOPTER), Keyword::Flying));
    let song = vec![Target::Object(bf(&s, P0, &TITANIAS_SONG))];
    let s = resolve_top(&cast(&s, P0, &DISENCHANT, song, Payment::from_pool()));
    assert!(animated(&s));
    assert!(!animated(&advance_until(&s, |s| s.turn.active_player == P1)));
}
