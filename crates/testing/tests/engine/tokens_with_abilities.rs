//! Behaviour tests for tokens that carry abilities of their own (the tokens' stats and text are
//! checked against the data by `card_data`).

use crate::common::*;

use crate::cards::ids::*;
use crate::cards::token_ids;

use mtg_engine::*;

fn token_card(id: &OracleId) -> CardDefinition {
    crate::cards::token(id).expect("a defined token")
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Illusion (XLN): sacrificed when a spell targets it ---------------------------------------

/// "When this creature becomes the target of a spell, sacrifice it."
#[test]
fn xln_illusion_is_sacrificed_when_a_spell_targets_it() {
    let s = Scenario::new()
        .permanent(
            P0,
            token_card(&token_ids::ILLUSION_2_2_BLUE_WHEN_THIS_CREATURE_BECOMES),
        )
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let illusion = named(&s, P0, "Illusion Token")[0];
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(illusion)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(named(&s, P0, "Illusion Token").is_empty());
}

#[test]
fn xln_illusion_ignores_abilities_that_target_it() {
    let pinger = CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        ));
    let s = Scenario::new()
        .permanent(
            P0,
            token_card(&token_ids::ILLUSION_2_2_BLUE_WHEN_THIS_CREATURE_BECOMES),
        )
        .permanent(P1, pinger)
        .active_player(P1)
        .build();
    let illusion = named(&s, P0, "Illusion Token")[0];
    let pinger = named(&s, P1, "Test Pinger")[0];
    let i = s
        .characteristics(pinger)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(
        &s,
        P1,
        pinger,
        i,
        vec![Target::Object(illusion)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Illusion Token").len(), 1);
}

// ----- Illusion (RNA): the creature it blocks doesn't untap --------------------------------------

/// "Whenever this creature blocks a creature, that creature doesn't untap during its controller's
/// next untap step."
#[test]
fn rna_illusion_keeps_the_blocked_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P1, token_card(&token_ids::ILLUSION_0_2_BLUE))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let illusion = named(&s, P1, "Illusion Token")[0];
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, illusion, bears);
    let s = settle(&s);
    // Through P1's turn into P0's next untap step.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "stays tapped");
    // The turn after that it untaps again.
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Demon (DOM) -------------------------------------------------------------------------------

fn demon_position(with_fodder: bool) -> GameState {
    let sc = Scenario::new()
        .permanent(
            P1,
            token_card(&token_ids::DEMON_6_6_BLACK_FLYING_TRAMPLE_AT_THE),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End);
    let sc = if with_fodder {
        sc.battlefield(P1, &[GRIZZLY_BEARS])
    } else {
        sc
    };
    sc.build()
}

/// "At the beginning of your upkeep, sacrifice another creature. If you can't, this creature deals
/// 6 damage to you."
#[test]
fn dom_demon_sacrifices_another_creature_at_upkeep() {
    let s = demon_position(true);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(named(&s, P1, "Demon Token").len(), 1);
}

#[test]
fn dom_demon_deals_six_damage_to_you_without_another_creature() {
    let s = demon_position(false);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(named(&s, P1, "Demon Token").len(), 1);
}

// ----- Elemental (RIX) with Rekindling Phoenix ---------------------------------------------------

fn phoenix_position(phoenix_in_graveyard: bool) -> GameState {
    let sc = Scenario::new()
        .permanent(P1, token_card(&token_ids::ELEMENTAL_0_1_RED))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End);
    let sc = if phoenix_in_graveyard {
        sc.graveyard(P1, &[REKINDLING_PHOENIX])
    } else {
        sc
    };
    sc.build()
}

/// "At the beginning of your upkeep, sacrifice this creature and return target card named
/// Rekindling Phoenix from your graveyard to the battlefield. It gains haste until end of turn."
#[test]
fn rix_elemental_brings_back_the_phoenix_with_haste() {
    let s = phoenix_position(true);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.step == Step::Upkeep && !s.stack.is_empty())
    });
    let s = if s.pending.is_some() {
        let phoenix = s
            .find_in_graveyard(P1, &REKINDLING_PHOENIX)
            .expect("the Phoenix is in the graveyard");
        choose_targets(&s, P1, vec![Target::Object(phoenix)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(named(&s, P1, "Elemental Token").is_empty(), "sacrificed");
    let phoenix = s
        .find_on_battlefield(P1, &REKINDLING_PHOENIX)
        .expect("the Phoenix returned");
    assert!(s.has_keyword(phoenix, Keyword::Haste));
    assert!(s.has_keyword(phoenix, Keyword::Flying));
}

/// With no Phoenix in the graveyard the ability has no target and is removed: the Elemental isn't
/// sacrificed.
#[test]
fn rix_elemental_without_a_phoenix_stays() {
    let s = phoenix_position(false);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    let s = settle(&s);
    assert_eq!(named(&s, P1, "Elemental Token").len(), 1);
}
