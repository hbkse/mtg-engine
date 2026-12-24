//! Behaviour tests for the green Assassin's Creed (ACR) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Aveline de Grandpré: "Whenever a creature you control with deathtouch
/// deals combat damage to a player, put that many +1/+1 counters on that
/// creature": not for a creature without deathtouch.
#[test]
fn aveline_grows_your_deathtouch_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AVELINE_DE_GRANDPRE, TYPHOID_RATS, GRIZZLY_BEARS])
        .build();
    let ids = [AVELINE_DE_GRANDPRE, TYPHOID_RATS, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &ids, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(ids.map(|id| pt(&s, id)), [(6, 6), (2, 2), (2, 2)]);
}

fn hunters_bow() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SILVERCOAT_LION])
        .hand(P0, &[HUNTERS_BOW, LIGHTNING_BOLT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    play(&s, P0, &HUNTERS_BOW, vec![])
}

/// Hunter's Bow: "attach it to target creature you control. That creature
/// deals damage equal to its power to up to one target creature you don't
/// control. Equipped creature has reach and ward {2}."
#[test]
fn hunters_bow_attaches_and_shoots() {
    let s = hunters_bow();
    let (bears, cub) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &BEAR_CUB));
    let shot = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let shot = resolve_top(&shot);
    assert!(shot.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(shot.has_keyword(bears, Keyword::Reach));
    // An opponent's Shock is countered unless they pay {2}.
    let shot = act(&shot, GameAction::pass(P0));
    let target = vec![Target::Object(bears)];
    let shocked = cast(&shot, P1, &SHOCK, target, Payment::from_pool());
    let shocked = pay(&resolve_top(&shocked), P1, None);
    assert!(shocked.stack.is_empty() && shocked.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // "Up to one": only attached.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Hunter's Bow's ruling: "If either creature is an illegal target as
/// Hunter's Bow's first ability tries to resolve, the creature you control
/// won't deal damage."
#[test]
fn hunters_bow_needs_your_creature_to_shoot() {
    let s = hunters_bow();
    let (bears, cub) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &BEAR_CUB));
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// P1 attacks P0, who has Palazzo Archers.
fn attacked_archers(attacker: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PALAZZO_ARCHERS])
        .battlefield(P1, &[attacker.clone(), MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let id = bf(&s, P1, attacker);
    (attack(&s, P1, &[id], P0), id)
}

/// Palazzo Archers: "Whenever a creature with flying attacks you or a
/// planeswalker you control, this creature deals damage equal to its power
/// to that creature."
#[test]
fn palazzo_archers_shoot_attacking_fliers() {
    let (s, _) = attacked_archers(&GRIZZLY_BEARS);
    assert!(s.stack.is_empty());
    let (s, angel) = attacked_archers(&SERRA_ANGEL);
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Palazzo Archers' ruling: off the battlefield as the trigger resolves, it
/// deals damage equal to its power as it last existed there.
#[test]
fn palazzo_archers_use_their_last_known_power() {
    let (s, angel) = attacked_archers(&SERRA_ANGEL);
    let (archers, mountain) = (bf(&s, P0, &PALAZZO_ARCHERS), bf(&s, P1, &MOUNTAIN));
    let target = vec![Target::Object(archers)];
    let s = cast(&s, P1, &LIGHTNING_BOLT, target, Payment::tap(&[mountain]));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &PALAZZO_ARCHERS).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// The Aesir Escape Valhalla: "Exile a permanent card from your graveyard.
/// You gain life equal to its mana value", then that many +1/+1 counters,
/// then both cards return to their owner's hand.
#[test]
fn the_aesir_escape_valhalla_plays_out() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT])
        .hand(P0, &[THE_AESIR_ESCAPE_VALHALLA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &THE_AESIR_ESCAPE_VALHALLA, vec![]));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let not_permanent = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&s, not_permanent, &ApplyFlags::NONE).is_err());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P0).life, 25);
    let targets = |s: &GameState| matches!(s.pending, Some(Decision::TriggerTargets { .. }));
    let s = advance_until(&s, targets);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(pt(&s, cub), (7, 7));
    let s = advance_until(&s, |s| {
        s.find_on_battlefield(P0, &THE_AESIR_ESCAPE_VALHALLA)
            .is_none()
    });
    assert!(s.find_in_hand(P0, &THE_AESIR_ESCAPE_VALHALLA).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// The Aesir Escape Valhalla with no permanent card to exile: no life, no
/// counters, and it still returns to hand.
#[test]
fn the_aesir_escape_valhalla_with_an_empty_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[THE_AESIR_ESCAPE_VALHALLA])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &THE_AESIR_ESCAPE_VALHALLA, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Viewpoint Synchronization, up to `found` basics found.
fn synchronize(found: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VIEWPOINT_SYNCHRONIZATION])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP, STEAM_VENTS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = play(&s, P0, &VIEWPOINT_SYNCHRONIZATION, vec![]);
    let picks = s.player(P0).library.iter().copied().take(found).collect();
    choose(&s, P0, picks)
}

/// Viewpoint Synchronization: "Put two of them onto the battlefield tapped
/// and the other into your hand."
#[test]
fn viewpoint_synchronization_finds_three_basics() {
    let s = synchronize(3);
    let (forest, mountain) = (
        find_in_library(&s, P0, &FOREST).unwrap(),
        find_in_library(&s, P0, &MOUNTAIN).unwrap(),
    );
    let s = choose(&s, P0, vec![forest, mountain]);
    for land in [&FOREST, &MOUNTAIN] {
        assert!(s.object(bf(&s, P0, land)).unwrap().tapped);
    }
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Viewpoint Synchronization's ruling: two or fewer basics all go onto the
/// battlefield, none into the hand.
#[test]
fn viewpoint_synchronization_finds_two_basics() {
    let s = synchronize(2);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert!(s.player(P0).hand.is_empty());
    let s = synchronize(1);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert!(s.player(P0).hand.is_empty());
}
