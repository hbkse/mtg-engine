//! Behaviour tests for the white Marvel Super Heroes (MSH) cards: each test
//! puts the card in a position and checks it does what its oracle text
//! says, on both faces of a double-faced card.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::effect::{Effect, Objects};
use mtg_engine::*;

/// The index of the front face's "Transform [this]" ability.
fn transform_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(
            |a| matches!(a, Ability::Activated(x) if x.effect == Effect::Transform(Objects::This)),
        )
        .expect("a transform ability")
}

fn has_activated_ability(s: &GameState, id: ObjectId) -> bool {
    s.abilities_of(id)
        .iter()
        .any(|a| matches!(a, Ability::Activated(_)))
}

/// Resolves the whole stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn jennifer_walters_stops_opponents_casting_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    // P0 may cast; P1, getting priority in response, may not.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P1));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn jennifer_walters_doesnt_stop_opponents_on_their_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .mana(P1, ManaType::Red, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn jennifer_walters_transforms_into_the_sensational_she_hulk() {
    let s = Scenario::new()
        .battlefield(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .counters(
            P0,
            &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let jen = s
        .find_on_battlefield(P0, &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK)
        .unwrap();
    let i = transform_index(&s, jen);
    let s = resolve_top(&activate(&s, P0, jen, i, vec![], Payment::from_pool()).unwrap());
    // Rule 712.15: the same object, keeping its counter.
    assert_eq!(face_name(&s, jen), "The Sensational She-Hulk");
    assert_eq!(s.power(jen), Some(7));
    assert_eq!(s.toughness(jen), Some(7));
    assert!(s.has_keyword(jen, Keyword::Trample));
    assert!(
        !has_activated_ability(&s, jen),
        "the front face's abilities are gone"
    );
}

#[test]
fn jennifer_walters_transforms_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let jen = s
        .find_on_battlefield(P0, &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK)
        .unwrap();
    let i = transform_index(&s, jen);
    assert!(activate(&s, P0, jen, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn the_sensational_she_hulk_can_be_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = try_cast_back_face(
        &s,
        P0,
        &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let hulk = s
        .find_on_battlefield(P0, &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK)
        .unwrap();
    assert_eq!(face_name(&s, hulk), "The Sensational She-Hulk");
    assert_eq!(s.power(hulk), Some(6));
}

#[test]
fn the_sensational_she_hulk_costs_her_own_mana_cost() {
    let s = Scenario::new()
        .hand(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    assert!(
        try_cast_back_face(
            &s,
            P0,
            &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK,
            vec![],
            Payment::from_pool(),
        )
        .is_err()
    );
}

#[test]
fn the_sensational_she_hulk_also_stops_opponents_casting() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn the_sensational_she_hulk_redirects_damage_once_each_turn() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK])
        .battlefield(P0, &[SIEGE_WURM, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    // The trigger targets any target: P1.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P1).life, 17, "that much damage: 3");
    // Rule 603.2h: not again this turn.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn monica_rambeau_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[MONICA_RAMBEAU_PHOTON_LIVING_LIGHT])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let monica = s
        .find_on_battlefield(P0, &MONICA_RAMBEAU_PHOTON_LIVING_LIGHT)
        .unwrap();
    assert!(s.has_keyword(monica, Keyword::Flying));
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(monica), Some(4));
}

#[test]
fn monica_rambeau_transforms_into_photon() {
    let s = Scenario::new()
        .battlefield(P0, &[MONICA_RAMBEAU_PHOTON_LIVING_LIGHT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let monica = s
        .find_on_battlefield(P0, &MONICA_RAMBEAU_PHOTON_LIVING_LIGHT)
        .unwrap();
    let i = transform_index(&s, monica);
    let s = resolve_top(&activate(&s, P0, monica, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, monica), "Photon, Living Light");
    assert_eq!(s.power(monica), Some(4));
    assert!(s.has_keyword(monica, Keyword::Hexproof));
    assert!(!has_activated_ability(&s, monica));
}

#[test]
fn photon_grows_each_other_creature_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[MONICA_RAMBEAU_PHOTON_LIVING_LIGHT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let photon = s
        .find_on_battlefield(P0, &MONICA_RAMBEAU_PHOTON_LIVING_LIGHT)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let plus = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(plus(bear), 1);
    assert_eq!(plus(photon), 0, "each other creature");
    assert_eq!(plus(theirs), 0, "you control");
    assert_eq!(s.power(photon), Some(5), "prowess");
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// How many permanents named `name` player 0 controls.
fn count_named(s: &GameState, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == name)
        .count()
}

#[test]
fn agent_of_atlas_and_kree_commandos_have_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_ATLAS, KREE_COMMANDOS])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    let kree = s.find_on_battlefield(P0, &KREE_COMMANDOS).unwrap();
    assert!(s.has_keyword(kree, Keyword::Flying));
    assert!(s.has_keyword(kree, Keyword::Vigilance));
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(atlas), Some(3));
    assert_eq!(s.power(kree), Some(3));
}

#[test]
fn hero_in_training_draws_and_gains_life_with_another_hero() {
    let play = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, others)
            .hand(P0, &[HERO_IN_TRAINING])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::White, 3)
            .build();
        resolve_all(&cast(
            &s,
            P0,
            &HERO_IN_TRAINING,
            vec![],
            Payment::from_pool(),
        ))
    };
    let with_hero = play(&[AGENT_OF_ATLAS]);
    assert!(with_hero.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(with_hero.player(P0).life, 22);
    let without = play(&[BEAR_CUB]);
    assert!(without.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(without.player(P0).life, 20, "no other Hero");
}

#[test]
fn avengers_assemble_pumps_heroes() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_ASSEMBLE, AGENT_OF_ATLAS, BEAR_CUB])
        .build();
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(atlas), s.toughness(atlas)), (Some(4), Some(4)));
    assert_eq!(s.power(bear), Some(2));
}

/// The end step trigger's condition: a Hero entered under your control,
/// or you attacked with a Hero, this turn; neither, no trigger.
#[test]
fn avengers_assemble_draws_at_end_step_after_a_hero_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_ASSEMBLE])
        .hand(P0, &[AGENT_OF_ATLAS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);
    let quiet = end(&s);
    assert!(quiet.stack.is_empty(), "no Hero entered or attacked");
    let s = resolve_top(&cast(&s, P0, &AGENT_OF_ATLAS, vec![], Payment::from_pool()));
    let s = end(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "A Hero entered the battlefield under your control this turn" is who
/// controlled it as it entered (rule 110.2): a Hero given away afterwards
/// still counts.
#[test]
fn avengers_assemble_counts_a_hero_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_ASSEMBLE])
        .hand(P0, &[AGENT_OF_ATLAS, HARMLESS_OFFERING])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &AGENT_OF_ATLAS, vec![], Payment::from_pool()));
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    let s = give_away(&s, P0, atlas);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn avengers_assemble_draws_at_end_step_after_a_hero_attacked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AVENGERS_ASSEMBLE, AGENT_OF_ATLAS])
        .library(P0, &[ISLAND])
        .build();
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    let s = attack(&s, P0, &[atlas], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn borough_backup_creates_two_heroes() {
    let s = Scenario::new()
        .hand(P0, &[BOROUGH_BACKUP])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &BOROUGH_BACKUP, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, "Hero Token"), 2);
    let hero = s.find_on_battlefield_named(P0, "Hero Token").unwrap();
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(2)));
    assert!(s.has_keyword(hero, Keyword::Vigilance));
}

#[test]
fn borough_backup_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[BOROUGH_BACKUP])
        .library(P0, &[BEAR_CUB, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &BOROUGH_BACKUP).unwrap();
    let i = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let plains = s.player(P0).library[1];
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &BOROUGH_BACKUP).is_some());
}

#[test]
fn captain_mar_vell_gives_flash_once_an_opponent_cast_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CAPTAIN_MAR_VELL_SPACE_BORN])
        .hand(P0, &[BOROUGH_BACKUP])
        .mana(P0, ManaType::White, 5)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let borough =
        |s: &GameState| try_cast(s, P0, &BOROUGH_BACKUP, vec![], Payment::from_pool()).is_ok();
    let passed = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(!borough(&passed), "no opponent spell yet");
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(borough(&s));
}

#[test]
fn colleen_wing_grows_and_scries_on_spells_targeting_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[COLLEEN_WING_STREET_SAMURAI, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let colleen = s
        .find_on_battlefield(P0, &COLLEEN_WING_STREET_SAMURAI)
        .unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grow = |target| {
        cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    let on_theirs = grow(theirs);
    assert_eq!(on_theirs.stack.len(), 1, "no trigger");
    let s = resolve_top(&grow(mine));
    // Scry 1: the Island goes to the bottom.
    let island = s.player(P0).library[0];
    let s = choose(&s, P0, vec![island]);
    assert_eq!(plus_counters(&s, colleen), 1);
    assert_eq!(s.player(P0).library.last(), Some(&island));
}

#[test]
fn mockingbird_grows_on_spells_targeting_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MOCKINGBIRD_ACE_AGENT, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bird = s.find_on_battlefield(P0, &MOCKINGBIRD_ACE_AGENT).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bird, Keyword::DoubleStrike));
    let grow = |target| {
        cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert_eq!(grow(theirs).stack.len(), 1, "no trigger");
    let s = resolve_top(&grow(mine));
    assert_eq!(plus_counters(&s, bird), 1);
}

/// The ∞ ability works only once The Mind Stone is harnessed: then at your
/// end step it blinks another nonland permanent you control (a new object,
/// rule 400.7, without its counters).
#[test]
fn the_mind_stone_blinks_once_harnessed() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MIND_STONE, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 6)
        .build();
    let stone = s.find_on_battlefield(P0, &THE_MIND_STONE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let end = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::End || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };
    let unharnessed = end(&s);
    assert!(unharnessed.pending.is_none() && unharnessed.stack.is_empty());

    let i = ability_index(&s, stone, "Harness");
    let s = resolve_top(&activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(stone).unwrap().harnessed);
    let s = end(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(back, bear);
    assert_eq!(plus_counters(&s, back), 0);
}

/// Nick Fury's power-up: two counters, then a Hero, Equipment or Vehicle
/// card from the top seven onto the battlefield, transformed if you like.
#[test]
fn nick_fury_powers_up_and_puts_a_hero_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[NICK_FURY_AGENT_OF_S_H_I_E_L_D])
        .library(
            P0,
            &[
                ISLAND,
                JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK,
                BEAR_CUB,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let nick = s
        .find_on_battlefield(P0, &NICK_FURY_AGENT_OF_S_H_I_E_L_D)
        .unwrap();
    let i = ability_index(&s, nick, "Power-up");
    let s = resolve_top(&activate(&s, P0, nick, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, nick), 2);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let jen = s.player(P0).library[1];
    assert_eq!(candidates, &vec![jen], "only the Hero");

    // Declining: nothing enters, and no transform question.
    let none = choose(&s, P0, vec![]);
    assert!(none.pending.is_none());
    assert_eq!(
        none.player(P0).library.len(),
        8,
        "all seven went to the bottom"
    );
    assert_eq!(
        none.object(none.player(P0).library[0]).unwrap().card.name,
        "Plains"
    );

    let s = choose(&s, P0, vec![jen]);
    let s = option(&s, P0, 1);
    let hulk = s
        .find_on_battlefield(P0, &JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK)
        .unwrap();
    assert_eq!(face_name(&s, hulk), "The Sensational She-Hulk");
    assert_eq!(s.player(P0).library.len(), 7);
}

#[test]
fn night_nurse_returns_a_permanent_card_put_into_your_graveyard_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[NIGHT_NURSE_HEALER_OF_HEROES])
        .graveyard_this_turn(P0, &[BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIGHT_NURSE_HEALER_OF_HEROES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "put there before this turn"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn okoye_creates_two_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[OKOYE_DORA_MILAJE_LEADER])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &OKOYE_DORA_MILAJE_LEADER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, "Soldier Token"), 2);
}

#[test]
fn okoye_gives_attacking_tokens_first_strike() {
    let soldier = || cards::token(&cards::token_ids::SOLDIER_1_1_WHITE).unwrap();
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OKOYE_DORA_MILAJE_LEADER])
        .permanent(P0, soldier())
        .permanent(P0, soldier())
        .build();
    let okoye = s
        .find_on_battlefield(P0, &OKOYE_DORA_MILAJE_LEADER)
        .unwrap();
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Soldier Token")
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &[okoye, soldiers[0]], P1);
    assert!(s.has_keyword(soldiers[0], Keyword::FirstStrike));
    assert!(
        !s.has_keyword(soldiers[1], Keyword::FirstStrike),
        "not attacking"
    );
    assert!(!s.has_keyword(okoye, Keyword::FirstStrike), "not a token");
}

#[test]
fn origin_of_the_avengers_chapter_one_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[ORIGIN_OF_THE_AVENGERS])
        .library(P0, &[ISLAND, PLAINS, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &ORIGIN_OF_THE_AVENGERS,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a scry, got {:?}", s.pending);
    };
    let island = s.player(P0).library[0];
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).library.last(), Some(&island));
}

/// Origin of the Avengers with `lore` lore counters, as P0's next main
/// phase begins (a lore counter is added and the chapter triggers).
fn origin_chapter(lore: u32, hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[ORIGIN_OF_THE_AVENGERS, BEAR_CUB])
        .counters(P0, &ORIGIN_OF_THE_AVENGERS, CounterKind::lore(), lore - 1)
        .hand(P0, hand)
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    resolve_top(&s)
}

#[test]
fn origin_of_the_avengers_chapter_two_puts_a_small_hero_onto_the_battlefield() {
    let s = origin_chapter(1, &[AGENT_OF_ATLAS, CAPTAIN_MARVEL_EARTHS_PROTECTOR]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let atlas = s.find_in_hand(P0, &AGENT_OF_ATLAS).unwrap();
    assert_eq!(candidates, &vec![atlas], "mana value 3 or less");
    let hand = s.player(P0).hand.len();
    let put = choose(&s, P0, vec![atlas]);
    assert!(put.find_on_battlefield(P0, &AGENT_OF_ATLAS).is_some());
    assert_eq!(put.player(P0).hand.len(), hand - 1, "no draw");
    // If you don't, draw a card.
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), hand + 1);
    assert!(declined.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn origin_of_the_avengers_chapter_three_grows_your_creatures() {
    let s = origin_chapter(2, &[]);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(
        s.find_in_graveyard(P0, &ORIGIN_OF_THE_AVENGERS).is_some(),
        "sacrificed after III"
    );
}

#[test]
fn panther_pounce_investigates_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[PANTHER_POUNCE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PANTHER_POUNCE,
        vec![Target::Player(P1), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P1, "Clue Token").is_some());
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_none());
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn patriot_protects_another_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PATRIOT_SHIELD_WIELDER, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let patriot = s.find_on_battlefield(P0, &PATRIOT_SHIELD_WIELDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, patriot, "{2}, {T}");
    assert!(
        activate(
            &s,
            P0,
            patriot,
            i,
            vec![Target::Object(patriot)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            patriot,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
}

#[test]
fn political_triumph_pays_off_on_the_fourth_plan_counter() {
    let plan = CounterKind::Named("plan".into());
    let enter = |plans: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[POLITICAL_TRIUMPH, BEAR_CUB])
            .counters(P0, &POLITICAL_TRIUMPH, plan.clone(), plans)
            .hand(P0, &[AGENT_OF_ATLAS])
            .library(P0, &[ISLAND, PLAINS])
            .mana(P0, ManaType::White, 2)
            .build();
        let s = resolve_all(&cast(&s, P0, &AGENT_OF_ATLAS, vec![], Payment::from_pool()));
        // Scry 1: keep it on top.
        resolve_all(&keep_all(&s))
    };
    let s = enter(0);
    let triumph = s.find_on_battlefield(P0, &POLITICAL_TRIUMPH).unwrap();
    assert_eq!(s.object(triumph).unwrap().counter(&plan), 1);

    let s = enter(3);
    assert!(s.find_in_graveyard(P0, &POLITICAL_TRIUMPH).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew the kept card");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, atlas), 1);
}

#[test]
fn quake_taps_a_creature_or_land_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[QUAKE_AGENT_OF_S_H_I_E_L_D])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let creature = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(creature.pending.is_none() && creature.stack.len() == 1);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn raft_security_officer_costs_less_against_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RAFT_SECURITY_OFFICER])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .build();
    let officer = s.find_on_battlefield(P0, &RAFT_SECURITY_OFFICER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, officer, "Tap target");
    let tap = |target| {
        activate(
            &s,
            P0,
            officer,
            i,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(tap(angel).is_err(), "power 4 costs the full {{2}}");
    let s = resolve_top(&tap(bear).unwrap());
    assert!(s.object(bear).unwrap().tapped);
}

/// Captain America, Super-Soldier enters with a shield counter (rule
/// 122.1c): damage to him is prevented and the counter removed. While he
/// has it, his controller has hexproof.
#[test]
fn captain_america_enters_shielded() {
    let s = Scenario::new()
        .hand(P0, &[CAPTAIN_AMERICA_SUPER_SOLDIER])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAPTAIN_AMERICA_SUPER_SOLDIER,
        vec![],
        Payment::from_pool(),
    ));
    let cap = s
        .find_on_battlefield(P0, &CAPTAIN_AMERICA_SUPER_SOLDIER)
        .unwrap();
    let shield = CounterKind::Named("shield".into());
    assert_eq!(s.object(cap).unwrap().counter(&shield), 1);
    // P1 casts at instant speed while P0 has priority passed to them.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "P0 has hexproof"
    );
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(cap)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s);
    assert!(s.object(cap).is_some(), "the damage was prevented");
    assert_eq!(s.object(cap).unwrap().damage, 0);
    assert_eq!(s.object(cap).unwrap().counter(&shield), 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = bolt(&s);
    assert!(
        s.find_in_graveyard(P0, &CAPTAIN_AMERICA_SUPER_SOLDIER)
            .is_some()
    );
}

/// Whenever Captain America, Wings of Freedom attacks, each other Hero you
/// control gets +X/+X, X his toughness (3 with two +1/+1 counters).
#[test]
fn captain_america_wings_of_freedom_pumps_other_heroes() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[CAPTAIN_AMERICA_WINGS_OF_FREEDOM, AGENT_OF_ATLAS, BEAR_CUB],
        )
        .counters(
            P0,
            &CAPTAIN_AMERICA_WINGS_OF_FREEDOM,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .build();
    let cap = s
        .find_on_battlefield(P0, &CAPTAIN_AMERICA_WINGS_OF_FREEDOM)
        .unwrap();
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[cap, bear], P1));
    assert_eq!((s.power(atlas), s.toughness(atlas)), (Some(5), Some(5)));
    assert_eq!(s.power(bear), Some(2), "not a Hero");
    assert_eq!(s.power(cap), Some(5), "other Heroes");
}

#[test]
fn captain_america_wings_of_freedom_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_AMERICA_WINGS_OF_FREEDOM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let cap = s
        .find_on_battlefield(P0, &CAPTAIN_AMERICA_WINGS_OF_FREEDOM)
        .unwrap();
    assert!(s.has_keyword(cap, Keyword::Flying));
    assert!(s.has_keyword(cap, Keyword::FirstStrike));
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cap)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "the Bolt was countered");
    assert!(s.object(cap).is_some());
}

#[test]
fn captain_marvel_powers_up_with_an_indestructible_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_MARVEL_EARTHS_PROTECTOR])
        .mana(P0, ManaType::White, 7)
        .build();
    let marvel = s
        .find_on_battlefield(P0, &CAPTAIN_MARVEL_EARTHS_PROTECTOR)
        .unwrap();
    assert!(!s.has_keyword(marvel, Keyword::Indestructible));
    let i = ability_index(&s, marvel, "Power-up");
    let power_up = |s: &GameState| activate(s, P0, marvel, i, vec![], Payment::from_pool());
    let s = resolve_top(&power_up(&s).unwrap());
    assert_eq!(s.power(marvel), Some(6));
    assert!(s.has_keyword(marvel, Keyword::Indestructible));
    assert!(s.has_keyword(marvel, Keyword::Lifelink));
}

/// Brave Brawler's power-up (rules 702.193a-b): the turn it entered, the
/// cost {4}{W} is reduced by its mana cost {1}{W} to {3}; it can be
/// activated only once.
#[test]
fn brave_brawler_powers_up_cheaper_the_turn_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BRAVE_BRAWLER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAVE_BRAWLER,
        vec![],
        Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        },
    ));
    let brawler = s.find_on_battlefield(P0, &BRAVE_BRAWLER).unwrap();
    let power_up = |s: &GameState| activate(s, P0, brawler, 1, vec![], Payment::from_pool());
    let s = resolve_top(&power_up(&s).unwrap());
    assert_eq!(s.power(brawler), Some(4));
    assert_eq!(s.player(P0).mana_pool.total(), 3, "paid {{3}}");
    assert!(power_up(&s).is_err(), "only once");
}

/// Power-up at full cost once the permanent didn't enter this turn.
#[test]
fn brave_brawler_full_cost_later() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAVE_BRAWLER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let brawler = s.find_on_battlefield(P0, &BRAVE_BRAWLER).unwrap();
    assert!(activate(&s, P0, brawler, 1, vec![], Payment::from_pool()).is_err());
}

/// P1's Bear Cub attacks P0 unblocked and deals its damage; the game
/// stops at end of combat with P0 holding priority. P1 also has an
/// untapped Savannah Lions that dealt no damage.
fn bear_cub_dealt_damage(p0_hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, p0_hand)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority == Some(P0)
    })
}

/// Red Guardian (flash) destroys a creature an opponent controls that
/// dealt damage this turn; one that didn't isn't a legal target.
#[test]
fn red_guardian_destroys_a_creature_that_dealt_damage() {
    let s = bear_cub_dealt_damage(&[RED_GUARDIAN_SUPER_SOLDIER]);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert_eq!(s.player(P0).life, 18);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RED_GUARDIAN_SUPER_SOLDIER,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Lions dealt no damage"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// The Sentry's entering makes the target opponent create The Void.
#[test]
fn the_sentry_gives_the_opponent_the_void() {
    let s = Scenario::new()
        .hand(P0, &[THE_SENTRY_GOLDEN_GUARDIAN])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SENTRY_GOLDEN_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    let void = s
        .find_on_battlefield(P1, &cards::token_ids::THE_VOID)
        .expect("P1 has The Void");
    assert_eq!(s.power(void), Some(5));
    assert!(s.has_keyword(void, Keyword::Indestructible));
    let sentry = s
        .find_on_battlefield(P0, &THE_SENTRY_GOLDEN_GUARDIAN)
        .unwrap();
    assert!(s.has_keyword(sentry, Keyword::Flying));
    assert!(s.has_keyword(sentry, Keyword::Vigilance));
    assert!(s.has_keyword(sentry, Keyword::Indestructible));
}

/// S.H.I.E.L.D. Spy Kit: +1/+1; when the equipped creature attacks alone,
/// it untaps and its controller scries 1.
#[test]
fn shield_spy_kit_untaps_a_lone_attacker_and_scries() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &S_H_I_E_L_D_SPY_KIT, P0, &BEAR_CUB)
        .library(P0, &[ISLAND, FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(3));
    let s = attack(&s, P0, &[cub], P1);
    assert!(s.object(cub).unwrap().tapped);
    let s = resolve_top(&s);
    let island = s.player(P0).library[0];
    let s = choose(&s, P0, vec![island]);
    assert!(!s.object(cub).unwrap().tapped);
    assert_eq!(
        s.player(P0).library.last(),
        Some(&island),
        "scried to the bottom"
    );
}

/// ... but not when it attacks with another creature.
#[test]
fn shield_spy_kit_needs_the_creature_to_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &S_H_I_E_L_D_SPY_KIT, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[cub, lions], P1);
    assert!(s.stack.is_empty());
    assert!(s.object(cub).unwrap().tapped);
}

/// Super Villain Lockup exiles a tapped creature an opponent controls
/// until it leaves; an untapped one isn't a legal target.
#[test]
fn super_villain_lockup_exiles_a_tapped_creature_until_it_leaves() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SUPER_VILLAIN_LOCKUP])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPER_VILLAIN_LOCKUP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Lions are untapped"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

/// Super-Soldier Serum: +2/+2, first strike, vigilance, and a legendary
/// Soldier in addition to its other types.
#[test]
fn super_soldier_serum_makes_a_legendary_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUPER_SOLDIER_SERUM, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    let c = s.characteristics(cub).unwrap();
    assert!(c.is_legendary());
    assert!(c.has_subtype("Soldier") && c.has_subtype("Bear"));
}

/// Whenever the enchanted creature attacks, any number of target Equipment
/// its controller controls are attached to it.
#[test]
fn super_soldier_serum_suits_up_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, BASILISK_COLLAR])
        .attached(P0, &SUPER_SOLDIER_SERUM, P0, &BEAR_CUB)
        .attached(P0, &ADVENTURING_GEAR, P0, &SAVANNAH_LIONS)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let collar = s.find_on_battlefield(P0, &BASILISK_COLLAR).unwrap();
    let gear = s.find_on_battlefield(P0, &ADVENTURING_GEAR).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(collar), Target::Object(gear)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(collar).unwrap().attached_to, Some(cub));
    assert_eq!(s.object(gear).unwrap().attached_to, Some(cub));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
}

/// ... and whenever it blocks.
#[test]
fn super_soldier_serum_suits_up_a_blocker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB, BASILISK_COLLAR])
        .attached(P0, &SUPER_SOLDIER_SERUM, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let collar = s.find_on_battlefield(P0, &BASILISK_COLLAR).unwrap();
    let s = attack(&s, P1, &[lions], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, cub, lions);
    let s = choose_targets(&s, P0, vec![Target::Object(collar)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(collar).unwrap().attached_to, Some(cub));
}

/// Take Up the Shield: a +1/+1 counter, lifelink and indestructible until
/// end of turn.
#[test]
fn take_up_the_shield_protects_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TAKE_UP_THE_SHIELD])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_UP_THE_SHIELD,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
}

/// Wakandan Drone Flock: an artifact creature with flying that scries 2
/// as it enters.
#[test]
fn wakandan_drone_flock_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[WAKANDAN_DRONE_FLOCK])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAKANDAN_DRONE_FLOCK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let (island, forest, plains) = (
        s.player(P0).library[0],
        s.player(P0).library[1],
        s.player(P0).library[2],
    );
    let s = choose(&s, P0, vec![island, forest]);
    assert_eq!(s.player(P0).library[0], plains, "both scried to the bottom");
    let flock = s.find_on_battlefield(P0, &WAKANDAN_DRONE_FLOCK).unwrap();
    assert!(s.has_keyword(flock, Keyword::Flying));
}

/// Web Up exiles a nonland permanent an opponent controls until it leaves
/// the battlefield.
#[test]
fn web_up_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[WEB_UP])
        .mana(P0, ManaType::White, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &WEB_UP, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// White Widow's first mode: a +1/+1 counter on each of up to two target
/// creatures.
#[test]
fn white_widow_puts_counters_on_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[WHITE_WIDOW_FREE_AGENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHITE_WIDOW_FREE_AGENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(cub), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(lions), Some(3));
}

/// Her second mode returns an artifact or enchantment card from her
/// controller's graveyard to their hand.
#[test]
fn white_widow_returns_an_artifact_or_enchantment_card() {
    let s = Scenario::new()
        .graveyard(P0, &[BASILISK_COLLAR, BEAR_CUB])
        .hand(P0, &[WHITE_WIDOW_FREE_AGENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHITE_WIDOW_FREE_AGENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(collar)]));
    assert!(s.find_in_hand(P0, &BASILISK_COLLAR).is_some());
}

fn teamwork(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Teamwork(ids)],
        ..Payment::from_pool()
    }
}

/// P0's Serra Angel attacks; P1, with Agent Maria Hill and a Bear Cub,
/// holds priority with Helicarrier Strike in hand.
fn angel_attacks() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[AGENT_MARIA_HILL, BEAR_CUB])
        .hand(P1, &[HELICARRIER_STRIKE])
        .library(P1, &[ISLAND])
        .mana(P1, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[angel], P1);
    apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap()
}

/// Helicarrier Strike deals 2 damage to an attacker ...
#[test]
fn helicarrier_strike_deals_two_damage() {
    let s = angel_attacks();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HELICARRIER_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// ... and 4 cast using teamwork. Agent Maria Hill, tapped to pay the
/// teamwork cost, gets a +1/+1 counter and draws a card.
#[test]
fn helicarrier_strike_with_teamwork_and_agent_maria_hill() {
    let s = angel_attacks();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let hill = s.find_on_battlefield(P1, &AGENT_MARIA_HILL).unwrap();
    let s = cast(
        &s,
        P1,
        &HELICARRIER_STRIKE,
        vec![Target::Object(angel)],
        teamwork(vec![hill]),
    );
    assert!(s.object(hill).unwrap().tapped);
    assert_eq!(s.stack.len(), 2, "the Strike and Maria Hill's trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(hill)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Tapping a creature for anything but teamwork doesn't trigger Maria
/// Hill, and teamwork 2 needs total power 2.
#[test]
fn agent_maria_hill_only_for_teamwork_costs() {
    let s = angel_attacks();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s2 = cast(
        &s,
        P1,
        &HELICARRIER_STRIKE,
        vec![Target::Object(angel)],
        teamwork(vec![bear]),
    );
    assert_eq!(s2.stack.len(), 1, "no trigger for the Bear Cub");
    let weak = CardDefinition::creature(
        OracleId::new("test-weak"),
        "Weakling",
        "{W}",
        &["Human"],
        1,
        1,
    );
    let s = Scenario::new().permanent(P1, weak).add_to(&s);
    let weakling = s.find_on_battlefield_named(P1, "Weakling").unwrap();
    let err = try_cast(
        &s,
        P1,
        &HELICARRIER_STRIKE,
        vec![Target::Object(angel)],
        teamwork(vec![weakling]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// P0 in their declare attackers step with these creatures.
fn ready_to_attack(cards: &[OracleId]) -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, cards)
        .build()
}

#[test]
fn agent_13_investigates_when_a_creature_attacks_alone() {
    let s = ready_to_attack(&[AGENT_13_SHARON_CARTER, BEAR_CUB]);
    let agent = s.find_on_battlefield(P0, &AGENT_13_SHARON_CARTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let together = attack(&s, P0, &[agent, bear], P1);
    assert!(together.stack.is_empty(), "not alone");
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

#[test]
fn agents_of_shield_pump_a_creature_attacking_alone() {
    let s = ready_to_attack(&[AGENTS_OF_S_H_I_E_L_D, BEAR_CUB]);
    let agents = s.find_on_battlefield(P0, &AGENTS_OF_S_H_I_E_L_D).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let together = attack(&s, P0, &[agents, bear], P1);
    assert!(together.stack.is_empty(), "not alone");
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

#[test]
fn luke_cage_grows_and_is_indestructible_attacking_alone() {
    let s = ready_to_attack(&[LUKE_CAGE_POWER_MAN, BEAR_CUB]);
    let luke = s.find_on_battlefield(P0, &LUKE_CAGE_POWER_MAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let together = attack(&s, P0, &[luke, bear], P1);
    assert!(together.stack.is_empty(), "not alone");
    let s = resolve_top(&attack(&s, P0, &[luke], P1));
    assert_eq!((s.power(luke), s.toughness(luke)), (Some(4), Some(5)));
    assert!(s.has_keyword(luke, Keyword::Indestructible));
}

#[test]
fn crowd_of_true_believers_pumps_a_creature_attacking_alone() {
    let s = ready_to_attack(&[CROWD_OF_TRUE_BELIEVERS, BEAR_CUB, SAVANNAH_LIONS]);
    let crowd = s.find_on_battlefield(P0, &CROWD_OF_TRUE_BELIEVERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, crowd, "{T}: Target");
    let boost = |s: &GameState| {
        activate(
            s,
            P0,
            crowd,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
    };
    assert!(
        boost(&attack(&s, P0, &[bear, lions], P1)).is_err(),
        "not attacking alone"
    );
    let s = resolve_top(&boost(&attack(&s, P0, &[bear], P1)).unwrap());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn agent_phil_coulson_grows_each_other_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_PHIL_COULSON, AGENT_OF_ATLAS, BEAR_CUB])
        .build();
    let coulson = s.find_on_battlefield(P0, &AGENT_PHIL_COULSON).unwrap();
    let atlas = s.find_on_battlefield(P0, &AGENT_OF_ATLAS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(coulson, Keyword::Vigilance));
    let i = ability_index(&s, coulson, "{T}: Put");
    let s = resolve_top(&activate(&s, P0, coulson, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, atlas), 1);
    assert_eq!(plus_counters(&s, bear), 0, "not a Hero");
    assert_eq!(plus_counters(&s, coulson), 0, "other");
}

/// Invisible Woman: counters you put on other Heroes make a Wall; counters
/// on her alone don't.
#[test]
fn invisible_woman_makes_a_wall_when_you_grow_other_heroes() {
    let grow = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[INVISIBLE_WOMAN_SUE_STORM, AGENT_PHIL_COULSON])
            .battlefield(P0, others)
            .build();
        let coulson = s.find_on_battlefield(P0, &AGENT_PHIL_COULSON).unwrap();
        let i = ability_index(&s, coulson, "{T}: Put");
        resolve_top(&activate(&s, P0, coulson, i, vec![], Payment::from_pool()).unwrap())
    };
    let alone = grow(&[]);
    assert!(alone.stack.is_empty(), "the counter went only on her");
    let s = grow(&[AGENT_OF_ATLAS]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(count_named(&declined, "Wall Token"), 0);
    let s = option(&s, P0, 1);
    let wall = s.find_on_battlefield_named(P0, "Wall Token").unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert!(
        s.has_keyword(
            s.find_on_battlefield(P0, &INVISIBLE_WOMAN_SUE_STORM)
                .unwrap(),
            Keyword::Lifelink
        )
    );
}

/// Murdock's Crusade: one mode, or both when cast using teamwork.
#[test]
fn murdocks_crusade_chooses_both_with_teamwork() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, PLAN_FOR_ALL_OUTCOMES])
        .hand(P0, &[MURDOCKS_CRUSADE, MURDOCKS_CRUSADE])
        .mana(P0, ManaType::White, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plan = s.find_on_battlefield(P1, &PLAN_FOR_ALL_OUTCOMES).unwrap();
    let card = s.find_in_hand(P0, &MURDOCKS_CRUSADE).unwrap();
    let cast_modes = |payment: Payment, mode: Option<usize>, modes: Vec<usize>, targets| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(payment)
                .mode(mode)
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // Without teamwork, only one mode.
    let err = cast_modes(
        Payment::from_pool(),
        None,
        vec![0, 1],
        vec![Target::Object(theirs), Target::Object(plan)],
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    // With teamwork, both, and not just one.
    let err = cast_modes(
        teamwork(vec![mine]),
        Some(0),
        vec![],
        vec![Target::Object(theirs)],
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    let s = resolve_top(
        &cast_modes(
            teamwork(vec![mine]),
            None,
            vec![0, 1],
            vec![Target::Object(theirs), Target::Object(plan)],
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &PLAN_FOR_ALL_OUTCOMES).is_none());
    assert_eq!(s.exile.len(), 2);
}

/// Agent Phil Coulson: "each other Hero you control" is every Hero
/// permanent, a noncreature changeling artifact too.
#[test]
fn agent_phil_coulson_counters_a_noncreature_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_PHIL_COULSON, FIRDOCH_CORE])
        .build();
    let coulson = s.find_on_battlefield(P0, &AGENT_PHIL_COULSON).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let i = ability_index(&s, coulson, "{T}: Put");
    let s = resolve_top(&activate(&s, P0, coulson, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(core)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}
