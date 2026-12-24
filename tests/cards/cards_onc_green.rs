//! Behaviour tests for the green cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn contaminant_grafter_proliferates_once_for_a_combat() {
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CONTAMINANT_GRAFTER, GRIZZLY_BEARS])
        .build();
    s.player_mut(P1).set_poison(1);
    let attackers = s.creatures_controlled_by(P0);
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P1).poison(), 2, "toxic 1");
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 3);
}

#[test]
fn contaminant_grafter_corrupted_draws_then_puts_a_land() {
    let end = |poison| {
        let mut s = Scenario::new()
            .battlefield(P0, &[CONTAMINANT_GRAFTER])
            .library(P0, &[FOREST, GRIZZLY_BEARS])
            .build();
        s.player_mut(P1).set_poison(poison);
        through_end_step(&s)
    };
    assert_eq!(end(2).player(P0).library.len(), 2);
    let s = end(3);
    let forest = s.find_in_hand(P0, &FOREST).expect("drawn first");
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    let put = choose(&s, P0, vec![forest]);
    assert!(put.find_on_battlefield(P0, &FOREST).is_some());
}

/// Glissa's Retriever dies with P1 at `poison`, its first trigger resolved.
fn retriever_dies(poison: u32) -> GameState {
    let mut s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[GLISSAS_RETRIEVER])
        .graveyard(P0, &[FOREST, SOL_RING])
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P1).set_poison(poison);
    let target = vec![Target::Object(bf(&s, P0, &GLISSAS_RETRIEVER))];
    let s = resolve_top(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    let s = resolve_top(&s);
    exiled(&s, &GLISSAS_RETRIEVER);
    s
}

#[test]
fn glissas_retriever_returns_a_card_for_a_corrupted_opponent() {
    let s = retriever_dies(3);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let two = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(ring), Target::Object(forest)],
    };
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

#[test]
fn glissas_retriever_uncorrupted_is_exiled_for_nothing() {
    let s = resolve_stack(&retriever_dies(2));
    let s = if s.pending.is_some() {
        resolve_stack(&choose_targets(&s, P0, vec![]))
    } else {
        s
    };
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn glissas_retriever_evades_power_two_or_less() {
    let s = Scenario::new()
        .battlefield(P0, &[GLISSAS_RETRIEVER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let beast = bf(&s, P0, &GLISSAS_RETRIEVER);
    assert!(s.cant_be_blocked_by(beast, bf(&s, P1, &GRIZZLY_BEARS)));
    assert!(!s.cant_be_blocked_by(beast, bf(&s, P1, &HILL_GIANT)));
}

#[test]
fn tangleweave_armor_without_a_commander_is_plus_zero() {
    let s = Scenario::new()
        .hand(P0, &[TANGLEWEAVE_ARMOR])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = cast(&s, P0, &TANGLEWEAVE_ARMOR, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(s.creatures_controlled_by(P0).len(), 1, "the 0/0 Germ died");
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let target = vec![Target::Object(angel)];
    let s = resolve_top(&use_ability(&s, P0, &TANGLEWEAVE_ARMOR, "Equip", target).unwrap());
    assert_eq!(pt(&s, angel), (4, 4));
}

#[test]
fn wurmquake_makes_a_wurm_of_the_mana_spent_and_one_more_when_corrupted() {
    for (poison, wurms) in [(2, 1), (3, 2)] {
        let mut s = Scenario::new()
            .hand(P0, &[WURMQUAKE])
            .graveyard(P0, &[WURMQUAKE])
            .mana(P0, ManaType::Green, 16)
            .build();
        s.player_mut(P1).set_poison(poison);
        let sizes = |s: &GameState| {
            let mut all: Vec<_> = s
                .permanents()
                .filter(|o| o.card.name == "Phyrexian Wurm Token")
                .map(|o| pt(s, o.id))
                .collect();
            all.sort();
            all
        };
        let s = resolve_top(&cast(&s, P0, &WURMQUAKE, vec![], Payment::from_pool()));
        assert_eq!(sizes(&s), vec![(6, 6); wurms]);
        let back = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        let card = s.player(P0).graveyard[0];
        let s = resolve_top(&cast_from(&s, P0, card, vec![], back).unwrap());
        assert_eq!(sizes(&s)[wurms..], vec![(10, 10); wurms]);
    }
}
