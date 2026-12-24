//! Behaviour tests for the white Darksteel (DST) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Hallow: the spell's damage is prevented and its amount gained.
#[test]
fn hallow_turns_a_spells_damage_into_life() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_AXE, HALLOW])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = go(&s, P0, &LAVA_AXE, vec![Target::Player(P1)]);
    let axe = Target::Object(spell_at(&s, 0));
    let s = resolve_stack(&go(&s, P0, &HALLOW, vec![axe]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 20));
}

/// Purge: an artifact creature or a black one, not any artifact.
#[test]
fn purge_takes_artifact_or_black_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, FLAYED_NIM, HILL_GIANT, CHROME_MOX])
        .hand(P0, &[PURGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let hits = |card: &OracleId| {
        let target = vec![Target::Object(on(&s, P1, card))];
        try_cast(&s, P0, &PURGE, target, Payment::from_pool()).is_ok()
    };
    assert!(hits(&ORNITHOPTER) && hits(&FLAYED_NIM));
    assert!(!hits(&HILL_GIANT) && !hits(&CHROME_MOX));
}

/// Pulse of the Fields comes back while an opponent is still ahead.
#[test]
fn pulse_of_the_fields_comes_back_when_behind() {
    for (life, back) in [(10, true), (16, false)] {
        let s = Scenario::new()
            .life(P0, life)
            .hand(P0, &[PULSE_OF_THE_FIELDS])
            .mana(P0, ManaType::White, 3)
            .build();
        let s = resolve_top(&go(&s, P0, &PULSE_OF_THE_FIELDS, vec![]));
        assert_eq!(s.player(P0).life, life + 4);
        assert_eq!(s.find_in_hand(P0, &PULSE_OF_THE_FIELDS).is_some(), back);
    }
}

/// Test of Faith: a counter for each damage it prevented.
#[test]
fn test_of_faith_grows_by_what_it_prevents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TEST_OF_FAITH, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&go(&s, P0, &TEST_OF_FAITH, vec![Target::Object(bears)]));
    let s = resolve_stack(&go(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}
