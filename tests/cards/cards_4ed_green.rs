//! Behaviour tests for the green Fourth Edition (4ED) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Naf's Asp: "Whenever this creature deals damage to a player, that
/// player loses 1 life at the beginning of their next draw step unless
/// they pay {1} before that draw step."
#[test]
fn nafs_asp_delays_a_life_loss_the_player_may_pay_off() {
    let s = Scenario::new()
        .battlefield(P0, &[NAFS_ASP])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let asp = s.find_on_battlefield(P0, &NAFS_ASP).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[asp], P1);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.player(P1).life, 19);
    // Unpaid: 1 life at their draw step.
    let unpaid = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(unpaid.turn.step, Step::Draw);
    assert_eq!(unpaid.player(P1).life, 18);
    // Paid during P0's end step.
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority == Some(P1));
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let index = queries::special_actions(&s, P1)[0].index;
    let s = act(
        &s,
        GameAction::TakeSpecialAction {
            player: P1,
            index,
            payment: Payment::tap(&[forest]),
        },
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P1).life, 19);
}
