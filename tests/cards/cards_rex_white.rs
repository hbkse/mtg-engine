//! Behaviour tests for the white cards of the Jurassic World Collection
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

/// Don't Move: "Destroy all tapped creatures. Until your next turn, whenever
/// a creature becomes tapped, destroy it."
#[test]
fn dont_move_destroys_tapped_creatures_until_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[DONT_MOVE, TWIDDLE])
        .battlefield_tapped(P0, &[HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[ELVISH_VISIONARY])
        .battlefield(P1, &[SERRA_ANGEL, RAGING_GOBLIN, CRAW_WURM])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&cast(&s, P0, &DONT_MOVE, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // One of its caster's own, this turn.
    let mine = bf(&s, P0, &ELVISH_VISIONARY);
    let s = cast(
        &s,
        P0,
        &TWIDDLE,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ELVISH_VISIONARY).is_none());
    // The opponent's attackers; not one with vigilance, which doesn't tap.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attackers = [bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &RAGING_GOBLIN)];
    let s = settle(&attack(&s, P1, &attackers, P0));
    assert!(s.find_on_battlefield(P1, &RAGING_GOBLIN).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // It ended as its caster's next turn began.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = settle(&attack(&s, P1, &[wurm], P0));
    assert!(s.object(wurm).unwrap().tapped);
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_some());
}
