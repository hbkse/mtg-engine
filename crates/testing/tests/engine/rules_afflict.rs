//! Afflict (rule 702.130): "Whenever this creature becomes blocked,
//! defending player loses N life."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn afflicted(instances: usize) -> CardDefinition {
    let mut card = CardDefinition::creature(
        OracleId::new("test-afflicted"),
        "Afflicted",
        "{3}{B}",
        &["Zombie"],
        4,
        4,
    );
    for _ in 0..instances {
        card = card.with_ability(Ability::afflict(2));
    }
    card
}

fn blocked_by(s: &GameState, attacker: ObjectId, blockers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    act(
        &s,
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker,
                })
                .collect(),
        )
        .build(),
    )
}

/// Rules 702.130a / 509.3c: blocked by two creatures, it becomes blocked
/// once: one trigger, and the defending player loses N life.
#[test]
fn rule_702_130a_afflict_triggers_once_however_many_block() {
    let s = at_declare_attackers(
        &Scenario::new()
            .permanent(P0, afflicted(1))
            .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield_named(P0, "Afflicted").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = blocked_by(&s, id, &[cub, bears]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Rule 702.130b: each instance triggers separately; unblocked, none does.
#[test]
fn rule_702_130b_each_afflict_triggers_separately() {
    let s = at_declare_attackers(
        &Scenario::new()
            .permanent(P0, afflicted(2))
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield_named(P0, "Afflicted").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let unblocked = blocked_by(&s, id, &[]);
    assert!(unblocked.stack.is_empty());
    let s = blocked_by(&s, id, &[cub]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
}

/// Rules 702.130a / 506.2: attacking a planeswalker, the defending player
/// is that planeswalker's controller.
#[test]
fn rule_702_130a_afflict_attacking_a_planeswalker() {
    let s = at_declare_attackers(
        &Scenario::new()
            .permanent(P0, afflicted(1))
            .permanent(P1, test_jace())
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield_named(P0, "Afflicted").unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: id,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = resolve_top(&blocked_by(&s, id, &[cub]));
    assert_eq!(s.player(P1).life, 18);
}
