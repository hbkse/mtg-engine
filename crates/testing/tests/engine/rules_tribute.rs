//! Tribute (rule 702.104): as the creature enters, an opponent chooses
//! whether to put N +1/+1 counters on it; "if tribute wasn't paid"
//! abilities check that choice (702.104b).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 2/2 with tribute 2 and "When this creature enters, if tribute wasn't
/// paid, you gain 3 life."
fn tributary() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tributary"),
        "Tributary",
        "{0}",
        &["Beast"],
        2,
        2,
    )
    .with_ability(Ability::tribute(2))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, if tribute wasn't paid, you gain 3 life."),
    )
}

/// Casts the Tributary; it resolves, and the tribute choice is pending.
fn cast_tributary() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .card_in_hand(P0, tributary())
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[MURDER])
        .build();
    let card = s.find_in_hand_named(P0, "Tributary").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let id = match &s.pending {
        Some(Decision::EnterChoice {
            player,
            object,
            kind: EnterChoiceKind::Tribute(2),
            ..
        }) => {
            assert_eq!(*player, P1, "the opponent is asked");
            *object
        }
        other => panic!("expected the tribute choice, got {other:?}"),
    };
    (s, id)
}

/// Rules 702.104a / 122.6a: the opponent pays tribute: it enters with two
/// +1/+1 counters, which that opponent put on it; the "if tribute wasn't
/// paid" ability doesn't trigger.
#[test]
fn rule_702_104a_tribute_paid_by_the_opponent() {
    let (s, id) = cast_tributary();
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 1
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the opponent answers"
    );
    let s = option(&s, P1, 1);
    assert_eq!(s.power(id), Some(4));
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::CountersPut { object, by, count: 2, .. } if *object == id && *by == P1
    )));
    assert!(s.stack.is_empty(), "nothing triggered");
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 702.104b / 603.4: tribute not paid: no counters, and the ability
/// triggers and resolves.
#[test]
fn rule_702_104b_tribute_not_paid() {
    let (s, id) = cast_tributary();
    let s = option(&s, P1, 0);
    assert_eq!(s.power(id), Some(2));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 702.104b: "if tribute wasn't paid" is judged on the creature as it
/// last existed: with the creature gone, the ability still resolves.
#[test]
fn rule_702_104b_the_trigger_resolves_after_the_creature_left() {
    let (s, id) = cast_tributary();
    let s = option(&s, P1, 0);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(id).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}
