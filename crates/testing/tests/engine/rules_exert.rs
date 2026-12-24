//! Exert (rule 701.43) as an optional cost to attack: "You may exert this
//! creature as it attacks" (701.43d, 508.1g), the linked "when you do"
//! triggered ability (607.2h), and "whenever you exert a creature", which
//! sees an exert paid as a cost to attack and one paid as an activation
//! cost (`Cost::ExertThis`) alike.

use crate::common::*;
use mtg_engine::*;

fn exerter_id() -> OracleId {
    OracleId::new("test-exerter")
}

/// "You may exert this creature as it attacks. When you do, target
/// creature gets +1/+1 until end of turn."
fn exerter() -> CardDefinition {
    CardDefinition::creature(exerter_id(), "Test Exerter", "{1}{W}", &["Human"], 2, 2)
        .with_ability(Ability::exert_as_it_attacks())
        .with_ability(
            Ability::triggered(
                Trigger::exerted_as_it_attacks(),
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("When you do, target creature gets +1/+1 until end of turn."),
        )
}

fn watcher_id() -> OracleId {
    OracleId::new("test-exert-watcher")
}

/// "Whenever you exert a creature, you gain 1 life." and "{T}, Exert this
/// creature: You gain 2 life."
fn watcher() -> CardDefinition {
    CardDefinition::creature(
        watcher_id(),
        "Test Exert Watcher",
        "{1}{W}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::exerts(Who::You),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you exert a creature, you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ExertThis],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{T}, Exert this creature: You gain 2 life."),
    )
}

fn celebrant_id() -> OracleId {
    OracleId::new("test-celebrant")
}

/// "If this creature hasn't been exerted this turn, you may exert it as it
/// attacks. When you do, after this phase, there is an additional combat
/// phase."
fn celebrant() -> CardDefinition {
    CardDefinition::creature(celebrant_id(), "Test Celebrant", "{2}{R}", &["Human"], 4, 1)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::exert_as_it_attacks_if_not_exerted_this_turn())
        .with_ability(
            Ability::triggered(
                Trigger::exerted_as_it_attacks(),
                vec![],
                Effect::additional_combat_phase(),
            )
            .with_text("When you do, after this phase, there is an additional combat phase."),
        )
}

fn at_attack(s: GameState) -> GameState {
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn declare(
    s: &GameState,
    attackers: &[ObjectId],
    exert: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let decl = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(P1),
        })
        .collect();
    let mut action = GameAction::declare_attackers(P0, decl);
    for e in exert {
        action = action.exert(*e);
    }
    apply(s, action.build(), &ApplyFlags::NONE)
}

/// Rules 701.43d / 508.1g / 607.2h: exerting the creature as it attacks is
/// an optional cost to attack named in the declaration; its linked "when
/// you do" ability then triggers (its target chosen as it's put on the
/// stack), and the creature doesn't untap during its controller's next
/// untap step (701.43a).
#[test]
fn rule_701_43d_exerting_as_it_attacks_triggers_the_linked_ability() {
    let s = at_attack(
        Scenario::new()
            .permanent(P0, exerter())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &exerter_id()).unwrap();
    let options = queries::attack_options(&s, P0);
    let option = options.iter().find(|o| o.attacker == id).unwrap();
    assert!(option.can_exert);
    assert!(option.exert_labels.is_some());
    let s = declare(&s, &[id], &[id]).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(id)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(id), Some(3));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(id).unwrap().tapped, "exerted: doesn't untap");
}

/// Rule 701.43d: the cost is optional: attacking without exerting it
/// triggers nothing, and the creature untaps as usual.
#[test]
fn rule_701_43d_attacking_without_exerting() {
    let s = at_attack(
        Scenario::new()
            .permanent(P0, exerter())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &exerter_id()).unwrap();
    let s = declare(&s, &[id], &[]).unwrap();
    assert!(s.stack.is_empty() && s.pending_triggers.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(id).unwrap().tapped);
}

/// Rules 701.43d / 508.1g: only a creature declared as an attacker with
/// that ability may be exerted as it attacks.
#[test]
fn rule_701_43d_only_an_attacker_with_the_ability_is_exerted() {
    let s = at_attack(
        Scenario::new()
            .permanent(P0, exerter())
            .permanent(P0, watcher())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &exerter_id()).unwrap();
    let other = s.find_on_battlefield(P0, &watcher_id()).unwrap();
    assert!(declare(&s, &[], &[id]).is_err(), "not attacking");
    assert!(
        declare(&s, &[id, other], &[other]).is_err(),
        "no such ability"
    );
    assert!(declare(&s, &[id], &[id, id]).is_err(), "named twice");
    let options = queries::attack_options(&s, P0);
    assert!(
        !options
            .iter()
            .find(|o| o.attacker == other)
            .unwrap()
            .can_exert
    );
}

/// Rules 701.43a / 701.43d: "whenever you exert a creature" sees a
/// creature exerted as it attacks and one exerted to pay an activation
/// cost.
#[test]
fn rule_701_43a_whenever_you_exert_sees_both_ways() {
    let s = at_attack(
        Scenario::new()
            .permanent(P0, exerter())
            .permanent(P0, watcher())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &exerter_id()).unwrap();
    let watcher = s.find_on_battlefield(P0, &watcher_id()).unwrap();
    let s = declare(&s, &[id], &[id]).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(id)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
    let i = ability_index(&s, watcher, "{T}, Exert");
    let s = activate(&s, P0, watcher, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 701.43d / 611.3a: "if this creature hasn't been exerted this
/// turn, you may exert it as it attacks": exerted in the first combat
/// (the linked ability adds a second), it can't be exerted in the second.
/// With vigilance it doesn't tap as it attacks (701.43b: exerting doesn't
/// tap).
#[test]
fn rule_701_43d_not_twice_when_the_ability_says_so() {
    let s = at_attack(
        Scenario::new()
            .permanent(P0, celebrant())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &celebrant_id()).unwrap();
    let s = declare(&s, &[id], &[id]).unwrap();
    assert!(!s.object(id).unwrap().tapped);
    let s = resolve_top(&s);
    let s = at_attack(s);
    assert_eq!(s.player(P1).life, 16);
    assert!(
        !queries::attack_options(&s, P0)
            .iter()
            .find(|o| o.attacker == id)
            .unwrap()
            .can_exert
    );
    assert!(declare(&s, &[id], &[id]).is_err());
    assert!(declare(&s, &[id], &[]).is_ok());
}
