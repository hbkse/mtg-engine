//! Behaviour tests for the red cards of Dominaria United Commander (DMC),
//! The Reaver Cleaver (home set PLST) included.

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

/// Mana Cannons: X is the number of colors of the spell, and a one-color
/// spell doesn't trigger it.
#[test]
fn mana_cannons_count_colors() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MANA_CANNONS])
        .hand(P0, &[WATCHWOLF, FUSION_ELEMENTAL, GRIZZLY_BEARS])
        .build();
    let shot = |s: &GameState, card: &OracleId| {
        let s = cast(s, P0, card, vec![], Payment::from_pool());
        resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    };
    let s = shot(&s, &WATCHWOLF);
    assert_eq!(s.player(P1).life, 18);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = shot(&s, &FUSION_ELEMENTAL);
    assert_eq!(s.player(P1).life, 13);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(s.pending.is_none() && s.stack.len() == 1);
}

/// Rosnakht: a Kobold for each spell of yours that targets it, and battle
/// cry.
#[test]
fn rosnakht_heroic_and_battle_cry() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ROSNAKHT_HEIR_OF_ROHGAHH, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .build();
    let (kobold, bears) = (
        bf(&s, P0, &ROSNAKHT_HEIR_OF_ROHGAHH),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = resolve_stack(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(called(&s, P0, "Kobolds of Kher Keep").is_empty());
    let s = resolve_stack(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(kobold)],
        Payment::from_pool(),
    ));
    assert_eq!(called(&s, P0, "Kobolds of Kher Keep").len(), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_stack(&attack(&s, P0, &[kobold, bears], P1));
    assert_eq!(pt(&s, bears), (6, 5));
    assert_eq!(pt(&s, kobold), (3, 4));
}

/// The Reaver Cleaver: that many Treasures for combat damage to a player or
/// to a planeswalker; the equipped creature's controller makes them.
#[test]
fn reaver_cleaver_makes_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THE_REAVER_CLEAVER, P0, &GRIZZLY_BEARS)
        .permanent(P1, test_jace())
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    let hit = |s: &GameState| {
        resolve_stack(&advance_until(s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        }))
    };
    let player = hit(&attack(&s, P0, &[bears], P1));
    assert_eq!(called(&player, P0, "Treasure").len(), 3);
    let jace = s.permanents_controlled_by(P1)[0];
    let walker = AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(jace),
    };
    let s = hit(&act(
        &s,
        GameAction::declare_attackers(P0, vec![walker]).build(),
    ));
    assert_eq!(called(&s, P0, "Treasure").len(), 3);
}
