//! Surge (rule 702.117): "You may cast this spell by paying [cost] rather
//! than its mana cost if you've cast another spell this turn"
//! (`Ability::surge`, `Condition::surge_cost_paid`).

use crate::common::*;

use mtg_engine::*;

/// "Bolt deals 2 damage to any target; 4 if its surge cost was paid.
/// Surge {R}" ({2}{R}{R} otherwise).
fn surger() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-surger"), "Surger", "{2}{R}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::IfElse {
                    condition: Box::new(Condition::surge_cost_paid()),
                    then: Box::new(Amount::Fixed(4)),
                    otherwise: Box::new(Amount::Fixed(2)),
                },
            },
        )
        .with_ability(Ability::surge("{R}"))
}

fn spark() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-spark"), "Spark", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(1),
        },
    )
}

fn surge() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

fn position() -> GameState {
    Scenario::new()
        .card_in_hand(P0, surger())
        .card_in_hand(P0, spark())
        .mana(P0, ManaType::Red, 2)
        .build()
}

/// Rule 702.117a: with no other spell cast this turn, the surge cost can't
/// be paid; the spell itself doesn't count (it's cast after the cost is
/// chosen, 601.2b / 601.2i).
#[test]
fn rule_702_117a_no_surge_without_another_spell() {
    let s = position();
    let card = s.find_in_hand_named(P0, "Surger").unwrap();
    assert!(cast_from(&s, P0, card, vec![Target::Player(P1)], surge()).is_err());
}

/// Rule 702.117a: after another spell this turn, the surge cost may be
/// paid, and "if its surge cost was paid" holds.
#[test]
fn rule_702_117a_surge_after_another_spell() {
    let s = position();
    let spark = s.find_in_hand_named(P0, "Spark").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spark,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let card = s.find_in_hand_named(P0, "Surger").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], surge()).unwrap());
    assert_eq!(s.player(P1).life, 15);
}

/// Rule 702.117a: "cast", not "resolved": a spell countered (here still on
/// the stack) counts.
#[test]
fn rule_702_117a_a_spell_still_on_the_stack_counts() {
    let s = position();
    let spark = s.find_in_hand_named(P0, "Spark").unwrap();
    let s = cast_from(
        &s,
        P0,
        spark,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let card = s.find_in_hand_named(P0, "Surger").unwrap();
    assert!(cast_from(&s, P0, card, vec![Target::Player(P1)], surge()).is_ok());
}

/// Rules 702.117a / 118.9: the surge cost is offered only once another spell
/// has been cast this turn.
#[test]
fn the_surge_cost_is_offered_only_when_it_can_be_paid() {
    let s = position();
    let offered = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Surger").unwrap();
        queries::cast_info(s, card, false).unwrap().alternative
    };
    assert_eq!(offered(&s), None);
    let spark = s.find_in_hand_named(P0, "Spark").unwrap();
    let on = vec![Target::Player(P1)];
    let s = cast_from(&s, P0, spark, on, Payment::from_pool()).unwrap();
    assert_eq!(offered(&s).as_deref(), Some("{R}"));
}
