//! Detain (rule 701.35): until its controller's next turn, the permanent
//! can't attack or block and its activated abilities can't be activated.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Rule 701.35a: the detained creature can't attack on its controller's
/// turn, nor activate its abilities (mana abilities included, 602.5); on
/// the detaining player's next turn the effect has ended.
#[test]
fn rule_701_35a_detain_until_your_next_turn() {
    let arrest = CardDefinition::sorcery(OracleId::new("test-arrest"), "Arrest", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::detain(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, arrest)
        .mana(P0, ManaType::White, 1)
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand_named(P0, "Arrest").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    assert!(
        activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).is_err(),
        "its activated abilities can't be activated"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        try_attack_enlisting(&s, P1, &[elves], &[], P0).is_err(),
        "it can't attack"
    );
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority == Some(P0));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    assert!(
        activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).is_ok(),
        "ended"
    );
}
