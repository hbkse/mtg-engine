//! Behaviour tests for the blue Lorwyn Eclipsed Commander (ECC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Subterfuge: the target creature, whoever controls it, flies and draws
/// its controller cards for its combat damage, this turn only.
#[test]
fn subterfuge_gives_flying_and_draws_for_damage() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SUBTERFUGE])
        .battlefield(P0, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &SUBTERFUGE, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.has_keyword(giant, Keyword::Flying));
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&hit_unblocked(&s, giant));
    assert_eq!(s.player(P0).hand.len(), hand + 3);
    let s = Scenario::new().unknown_library(P1, 3).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.has_keyword(giant, Keyword::Flying));
    assert_eq!(s.abilities_of(giant).len(), 0);
}

/// Subterfuge's encore token has the ability too, and may give it to itself.
#[test]
fn subterfuge_encored_targets_itself() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[SUBTERFUGE])
        .unknown_library(P0, 5)
        .build();
    let s = activate_from_graveyard(&s, P0, &SUBTERFUGE, "Encore", Payment::from_pool());
    let token = bf(&s, P0, &SUBTERFUGE);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(token)]),
        None => s,
    };
    let s = resolve_stack(&s);
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = resolve_stack(&hit_unblocked(&s, token));
    assert_eq!(s.player(P0).hand.len(), 3);
}
