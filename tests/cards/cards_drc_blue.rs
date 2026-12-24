//! Aetherdrift Commander (DRC) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Prophet of the Scarab: draws the greater of the Zombies you control and
/// the Zombie cards in your graveyard.
#[test]
fn prophet_of_the_scarab_draws_the_greater_count() {
    let draws = |battlefield: &[OracleId], graveyard: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[PROPHET_OF_THE_SCARAB])
            .battlefield(P0, battlefield)
            .graveyard(P0, graveyard)
            .battlefield(P1, &[WALKING_CORPSE, WALKING_CORPSE, WALKING_CORPSE])
            .graveyard(P1, &[WALKING_CORPSE, WALKING_CORPSE, WALKING_CORPSE])
            .mana(P0, ManaType::Blue, 5)
            .unknown_library(P0, 10)
            .build();
        let s = resolve_stack(&cast(
            &s,
            P0,
            &PROPHET_OF_THE_SCARAB,
            vec![],
            Payment::from_pool(),
        ));
        s.player(P0).hand.len()
    };
    let (z, bear) = (WALKING_CORPSE, GRIZZLY_BEARS);
    assert_eq!(draws(&[], &[]), 1, "itself");
    assert_eq!(
        draws(&[z.clone(), bear.clone()], std::slice::from_ref(&z)),
        2
    );
    assert_eq!(draws(&[], &[z.clone(), z.clone(), z, bear]), 3);
}

/// Rhet-Tomb Mystic: creature cards in your hand have cycling {1}{U}; no
/// other card, and not the opponent's.
#[test]
fn rhet_tomb_mystic_gives_creature_cards_cycling() {
    let s = Scenario::new()
        .battlefield(P0, &[RHET_TOMB_MYSTIC])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST])
        .build();
    let cycles = |s: &GameState, id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Cycling { .. }))
    };
    assert!(!cycles(&s, s.find_in_hand(P0, &SHOCK).unwrap()));
    assert!(!cycles(&s, s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap()));
    let s = resolve_top(&cycle(&s, P0, &GRIZZLY_BEARS));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}
