//! Training (rule 702.149): "Whenever this creature and at least one other
//! creature with power greater than this creature's power attack, put a
//! +1/+1 counter on this creature"; "when this creature trains" (702.149c).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Recruit" 1/1 with training and "Whenever this creature trains,
/// you gain 1 life."
fn recruit() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-recruit"),
        "Test Recruit",
        "{W}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::training())
    .with_ability(Ability::triggered(
        Trigger::trains(),
        vec![],
        Effect::gain_life(1),
    ))
}

fn attack_with(others: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .permanent(P0, recruit())
        .battlefield(P0, others)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Recruit").unwrap();
    let mut attackers = vec![me];
    for o in others {
        attackers.push(s.find_on_battlefield(P0, o).unwrap());
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &attackers, P1);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState) -> u32 {
    let me = s.find_on_battlefield_named(P0, "Test Recruit").unwrap();
    s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn training_needs_another_attacker_with_greater_power() {
    // Rule 702.149a: a 2/2 attacking with it has greater power.
    let s = attack_with(&[GRIZZLY_BEARS]);
    assert_eq!(counters(&s), 1);
    // Rule 702.149c: it trained.
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn training_doesnt_trigger_alone_or_with_equal_power() {
    let s = attack_with(&[]);
    assert_eq!(counters(&s), 0);
    let s = attack_with(&[LLANOWAR_ELVES]);
    assert_eq!(counters(&s), 0, "1/1 isn't greater");
    assert_eq!(s.player(P0).life, 20);
}
