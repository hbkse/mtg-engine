//! Behaviour tests for the black cards of Dominaria United Commander (DMC).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents `player` controls with this name.
fn called(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && s.characteristics(o.id)
                    .is_some_and(|c| c.name.trim_end_matches(" Token") == name)
        })
        .map(|o| o.id)
        .collect()
}

/// Activated Sleeper copies a creature card put into any graveyard from the
/// battlefield this turn, not one that was there or was milled; it's a
/// Phyrexian too, and the copied enters ability works.
#[test]
fn activated_sleeper_copies_what_died_this_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MURDER, ACTIVATED_SLEEPER])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard_this_turn(P0, &[HILL_GIANT])
        .battlefield(P1, &[ELVISH_VISIONARY])
        .unknown_library(P0, 3)
        .build();
    let elf = bf(&s, P1, &ELVISH_VISIONARY);
    let s = play(&s, P0, &MURDER, vec![Target::Object(elf)]);
    let s = play(&s, P0, &ACTIVATED_SLEEPER, vec![]);
    let hand = s.player(P0).hand.len();
    let elf = s.find_in_graveyard(P1, &ELVISH_VISIONARY).unwrap();
    for other in [&SERRA_ANGEL, &HILL_GIANT] {
        let card = s.find_in_graveyard(P0, other).unwrap();
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![card],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let none = choose(&s, P0, vec![]);
    assert!(
        none.find_in_graveyard(P0, &ACTIVATED_SLEEPER).is_some(),
        "a 0/0"
    );
    let s = choose(&s, P0, vec![elf]);
    let copy = called(&s, P0, "Elvish Visionary")[0];
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_subtype("Phyrexian") && c.has_subtype("Elf") && !c.has_subtype("Shapeshifter"));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Moira returns a creature card that died this turn, one that died in the
/// same combat damage step included, but not one that was there before.
#[test]
fn moira_returns_what_died_beside_her() {
    let s = Scenario::new()
        .battlefield(P0, &[MOIRA_URBORG_HAUNT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let (moira, bears) = (bf(&s, P0, &MOIRA_URBORG_HAUNT), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[moira, bears], P1);
    let s = block(&to_declare_blockers(&s), P1, bf(&s, P1, &HILL_GIANT), bears);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(angel)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    bf(&s, P0, &GRIZZLY_BEARS);
}
