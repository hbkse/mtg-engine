//! Behaviour tests for the white cards of Dominaria United Commander (DMC).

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

/// Robaran Mercenaries has the activated abilities of your legendary
/// creatures only, and pays their costs itself.
#[test]
fn robaran_mercenaries_borrows_from_legends() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[
                ROBARAN_MERCENARIES,
                ROYAL_ASSASSIN,
                KIKI_JIKI_MIRROR_BREAKER,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let robaran = bf(&s, P0, &ROBARAN_MERCENARIES);
    let texts: Vec<_> = s
        .abilities_of(robaran)
        .into_iter()
        .filter(|a| matches!(a, Ability::Activated(_)))
        .collect();
    assert_eq!(texts.len(), 1, "Kiki-Jiki's, not Royal Assassin's");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, robaran, "copy of target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            robaran,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(robaran).unwrap().tapped);
    assert_eq!(called(&s, P0, "Grizzly Bears").len(), 2);
}

/// Zeriam's trigger: each Griffin you control that hits a player, tokens
/// included; not other creatures.
#[test]
fn zeriam_makes_griffins() {
    let s = Scenario::new()
        .battlefield(P0, &[ZERIAM_GOLDEN_WIND, GRIFFIN_SENTINEL, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let attackers = s.permanents_controlled_by(P0);
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    let griffins = called(&s, P0, "Griffin");
    assert_eq!(griffins.len(), 2);
    assert!(s.has_keyword(griffins[0], Keyword::Flying));
    assert_eq!(pt(&s, griffins[0]), (2, 2));
}

/// Historian's Boon: a Soldier for each nontoken enchantment, an Angel as a
/// Saga's final chapter triggers.
#[test]
fn historians_boon_rewards_enchantments_and_finished_sagas() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HISTORIANS_BOON, GLORIOUS_ANTHEM])
        .build();
    let s = resolve_top(&play(&s, P0, &HISTORIANS_BOON, vec![]));
    let s = resolve_top(&play(&s, P0, &GLORIOUS_ANTHEM, vec![]));
    assert_eq!(called(&s, P0, "Soldier").len(), 2);
    for (lore, angels) in [(0, 0), (1, 1)] {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Draw)
            .battlefield(P0, &[HISTORIANS_BOON, HISTORY_OF_BENALIA])
            .counters(P0, &HISTORY_OF_BENALIA, CounterKind::lore(), lore)
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
        let s = resolve_stack(&s);
        let made = called(&s, P0, "Angel");
        assert_eq!(made.len(), angels);
        if let Some(angel) = made.first() {
            assert_eq!(pt(&s, *angel), (4, 4));
        }
    }
}
