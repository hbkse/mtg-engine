//! Behaviour tests for the blue cards of the Jurassic World Collection
//! (REX): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or something is asked.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Cresting Mosasaurus: cast for its emerge cost, reduced by the sacrificed
/// creature's mana value, it returns each creature that isn't a Dinosaur.
#[test]
fn cresting_mosasaurus_emerges_and_returns_non_dinosaurs() {
    let s = Scenario::new()
        .hand(P0, &[CRESTING_MOSASAURUS])
        .battlefield(P0, &[HILL_GIANT, RAPTOR_COMPANION, GRIZZLY_BEARS])
        .battlefield(
            P1,
            &[SERRA_ANGEL, NEST_ROBBER, WOODLAND_CHANGELING, SOL_RING],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let id = s.find_in_hand(P0, &CRESTING_MOSASAURUS).unwrap();
    let s = cast_from(
        &s,
        P0,
        id,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(bf(&s, P0, &HILL_GIANT))],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{6}}{{U}} less 4");
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &CRESTING_MOSASAURUS).is_some());
    assert!(s.find_on_battlefield(P0, &RAPTOR_COMPANION).is_some());
    assert!(s.find_on_battlefield(P1, &NEST_ROBBER).is_some());
    assert!(s.find_on_battlefield(P1, &WOODLAND_CHANGELING).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// Put onto the battlefield without being cast, it does nothing.
#[test]
fn cresting_mosasaurus_not_cast_returns_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDSHIFT])
        .battlefield(P0, &[CRESTING_MOSASAURUS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let me = bf(&s, P0, &CRESTING_MOSASAURUS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_ne!(bf(&s, P0, &CRESTING_MOSASAURUS), me);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}
