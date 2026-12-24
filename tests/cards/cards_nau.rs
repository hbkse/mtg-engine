//! Behaviour tests for the Nauctis (NAU) cards: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn hand(s: &GameState, card: &OracleId) -> ObjectId {
    s.find_in_hand(P0, card).unwrap()
}

/// The index of the permanent's first activated ability at or after `from`.
fn activated(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap()
}

/// Descend 8: seven permanent cards aren't enough (a sorcery doesn't count).
#[test]
fn abyssal_lotus_needs_eight_permanent_cards() {
    let at = |n: usize| {
        Scenario::new()
            .battlefield(P0, &[ABYSSAL_LOTUS])
            .graveyard(P0, &vec![FOREST; n])
            .graveyard(P0, &[DIVINATION])
            .build()
    };
    let tap = |s: &GameState| {
        let lotus = bf(s, P0, &ABYSSAL_LOTUS);
        activate_for_mana(
            s,
            P0,
            lotus,
            activated(s, lotus),
            Payment::from_pool(),
            ManaType::Blue,
        )
        .unwrap()
    };
    let seven = at(7);
    let lotus = bf(&seven, P0, &ABYSSAL_LOTUS);
    let i = activated(&seven, lotus);
    assert!(activate(&seven, P0, lotus, i, vec![], Payment::from_pool()).is_err());
    let s = tap(&at(8));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
    exiled(&s, &ABYSSAL_LOTUS);
}

#[test]
fn abyssal_lotus_enters_tapped() {
    let s = Scenario::new().hand(P0, &[ABYSSAL_LOTUS]).build();
    let s = play(&s, P0, &ABYSSAL_LOTUS, vec![]);
    assert!(s.object(bf(&s, P0, &ABYSSAL_LOTUS)).unwrap().tapped);
}

#[test]
fn calmwater_mentor_finds_small_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CALMWATER_MENTOR])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &CALMWATER_MENTOR, vec![]));
    let find = |c| find_in_library(&s, P0, c).unwrap();
    let (bears, giant, thopter) = (find(&GRIZZLY_BEARS), find(&HILL_GIANT), find(&ORNITHOPTER));
    let s = option(&s, P0, 1);
    let too_big = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giant],
    };
    assert!(apply(&s, too_big, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![bears, thopter]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}

/// The discarded land is exiled, then enters tapped at the next end step.
#[test]
fn goramou_brings_back_a_discarded_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GORAMOU_THE_CORAL_TAKEN])
        .hand(P0, &[FOREST, MOUNTAIN, TORMENTING_VOICE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = hand(&s, &FOREST);
    let s = cast(
        &s,
        P0,
        &TORMENTING_VOICE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let forest = s.player(P0).graveyard[0];
    let declined = resolve_stack(&choose(&s, P0, vec![]));
    assert!(exiled_owned_by(&declined, P0).is_empty());
    let s = resolve_stack(&choose(&s, P0, vec![forest]));
    exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

#[test]
fn goramou_enters_with_a_blood_token() {
    let s = Scenario::new()
        .hand(P0, &[GORAMOU_THE_CORAL_TAKEN])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_stack(&play(&s, P0, &GORAMOU_THE_CORAL_TAKEN, vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

#[test]
fn ring_of_unity_gives_your_artifacts_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[RING_OF_UNITY, ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let theirs = bf(&s, P1, &ORNITHOPTER);
    assert!(
        !s.abilities_of(theirs)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
    let mine = bf(&s, P0, &ORNITHOPTER);
    let i = activated(&s, mine);
    let s = activate(&s, P0, mine, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// {6}{U}{U} with two blue pips on the battlefield costs {4}{U}{U}.
#[test]
fn salinae_costs_less_by_devotion_to_blue() {
    let at = |mana| {
        let s = Scenario::new()
            .battlefield(P0, &[AIR_ELEMENTAL])
            .hand(P0, &[SALINAE_THE_OCEAN_MOTHER])
            .mana(P0, ManaType::Blue, mana)
            .build();
        let card = hand(&s, &SALINAE_THE_OCEAN_MOTHER);
        cast_from(&s, P0, card, vec![], Payment::from_pool())
    };
    assert!(at(5).is_err());
    assert!(at(6).is_ok());
}

/// The copy is a 1/1 Fish as well as a Bear, and resolves first as a token.
#[test]
fn salinae_copies_a_creature_spell_as_a_fish() {
    let s = Scenario::new()
        .battlefield(P0, &[SALINAE_THE_OCEAN_MOTHER])
        .hand(P0, &[GRIZZLY_BEARS, SOL_RING, DIVINATION])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let token = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, token), (1, 1));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Fish") && c.has_subtype("Bear"));
    let s = resolve_stack(&s);
    let ring = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    let ring_token = bf(&ring, P0, &SOL_RING);
    let c = ring.characteristics(ring_token).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!(pt(&ring, ring_token), (1, 1));
}

/// Exhaust: once only, and the depletion counter does nothing by itself.
#[test]
fn shimmering_citadel_draws_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMMERING_CITADEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = use_ability(&s, P0, &SHIMMERING_CITADEL, "Exhaust", vec![]).unwrap();
    let mut s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 21);
    let land = bf(&s, P0, &SHIMMERING_CITADEL);
    let depletion = CounterKind::Named("depletion".to_string());
    assert_eq!(s.object(land).unwrap().counters.get(&depletion), Some(&1));
    s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(land).unwrap().tapped);
    assert!(use_ability(&s, P0, &SHIMMERING_CITADEL, "Exhaust", vec![]).is_err());
}

/// Three permanent cards in the graveyard: {3}{B}{B}. The instant isn't one.
#[test]
fn tecton_costs_less_and_draws_for_sacrifices() {
    let at = |mana| {
        let s = Scenario::new()
            .graveyard(P0, &[FOREST, GRIZZLY_BEARS, SOL_RING, DIVINATION])
            .hand(P0, &[TECTON_MALIGNANT_RUIN])
            .mana(P0, ManaType::Black, mana)
            .build();
        let card = hand(&s, &TECTON_MALIGNANT_RUIN);
        cast_from(&s, P0, card, vec![], Payment::from_pool())
    };
    assert!(at(4).is_err());
    assert!(at(5).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[TECTON_MALIGNANT_RUIN, MIND_STONE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}
