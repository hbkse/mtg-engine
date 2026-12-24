//! Unleash (rule 702.98): "You may have this permanent enter with an
//! additional +1/+1 counter on it" and "This permanent can't block as long
//! as it has a +1/+1 counter on it."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn brute() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-brute"),
        "Test Brute",
        "{R}",
        &["Ogre"],
        2,
        2,
    )
    .unleash()
}

/// Casts the brute and answers its unleash choice; then P1 attacks with
/// Grizzly Bears and the brute tries to block.
fn unleashed(answer: usize) -> (GameState, ObjectId, Result<GameState, InvalidAction>) {
    let s = Scenario::new()
        .card_in_hand(P0, brute())
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let card = s.find_in_hand_named(P0, "Test Brute").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Unleash,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, answer);
    let me = s.find_on_battlefield_named(P0, "Test Brute").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: me,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    (s, me, blocked)
}

/// Rule 702.98a: unleashed, it enters with a +1/+1 counter and can't
/// block.
#[test]
fn rule_702_98a_unleashed_enters_with_a_counter_and_cant_block() {
    let (s, me, blocked) = unleashed(1);
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(blocked.is_err(), "it can't block with a +1/+1 counter");
}

/// Rule 702.98a: declined, it enters without the counter and may block.
#[test]
fn rule_702_98a_declined_unleash_can_block() {
    let (s, me, blocked) = unleashed(0);
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(blocked.is_ok());
}
