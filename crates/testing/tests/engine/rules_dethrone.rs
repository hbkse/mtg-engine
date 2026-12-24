//! Dethrone (rule 702.105): "Whenever this creature attacks the player with
//! the most life or tied for most life, put a +1/+1 counter on this
//! creature."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Usurper" 2/2 with `n` instances of dethrone.
fn usurper(n: usize) -> CardDefinition {
    let card = CardDefinition::creature(
        OracleId::new("test-usurper"),
        "Test Usurper",
        "{B}",
        &["Human"],
        2,
        2,
    );
    (0..n).fold(card, |card, _| card.with_ability(Ability::dethrone()))
}

/// P0 attacks with a creature with dethrone, at these life totals.
fn attacked(instances: usize, mine: i32, theirs: i32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .permanent(P0, usurper(instances))
        .life(P0, mine)
        .life(P1, theirs)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Usurper").unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[me], P1);
    (s, me)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Rule 702.105a: it triggers against the player with the most life, or
/// tied for it, and not against one with less.
#[test]
fn rule_702_105a_the_player_with_the_most_life() {
    for (mine, theirs, triggers) in [(10, 20, 1), (20, 20, 1), (20, 19, 0)] {
        let (s, me) = attacked(1, mine, theirs);
        assert_eq!(s.stack.len(), triggers, "{mine} against {theirs}");
        if triggers == 1 {
            assert_eq!(counters(&resolve_top(&s), me), 1);
        }
    }
}

/// Rule 702.105a: who has the most life is looked at as the creature
/// attacks, not again as the ability resolves.
#[test]
fn rule_702_105a_life_totals_changing_later_dont_matter() {
    let (mut s, me) = attacked(1, 10, 20);
    s.players[1].life = 5;
    assert_eq!(counters(&resolve_top(&s), me), 1);
}

/// Rule 702.105b: each instance triggers separately.
#[test]
fn rule_702_105b_each_instance_triggers() {
    let (mut s, me) = attacked(2, 20, 20);
    assert_eq!(s.stack.len(), 2);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(counters(&s, me), 2);
}

/// Rule 508.1b: attacking that player's planeswalker isn't attacking them.
#[test]
fn rule_508_1b_not_for_a_planeswalker() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{3}",
        "Test",
        3,
    );
    let s = Scenario::new()
        .permanent(P0, usurper(1))
        .permanent(P1, walker)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Usurper").unwrap();
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    let s = apply(
        &to_declare_attackers(&s),
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: me,
                target: AttackTarget::Planeswalker(walker),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.stack.is_empty());
}
