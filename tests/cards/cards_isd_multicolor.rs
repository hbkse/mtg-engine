//! Behaviour tests for the multicolored Innistrad (ISD) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Geist of Saint Traft: hexproof; an Angel attacks with it and is exiled at
/// end of combat.
#[test]
fn geist_of_saint_traft_attacks_with_a_temporary_angel() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GEIST_OF_SAINT_TRAFT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let g = s.find_on_battlefield(P0, &GEIST_OF_SAINT_TRAFT).unwrap();
    assert!(s.has_keyword(g, Keyword::Hexproof));
    let s = attack(&s, P0, &[g], P1);
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Angel Token"), 1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 14, "2 + 4");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Angel Token"), 0, "exiled at end of combat");
}

/// Evil Twin: a copy of a creature that can destroy creatures with its name.
#[test]
fn evil_twin_copies_a_creature_and_destroys_its_namesakes() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[EVIL_TWIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &EVIL_TWIN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let s = choose(&s, P0, vec![bears]);
    let twin = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .unwrap()
        .id;
    assert_eq!(stats(&s, twin), (Some(2), Some(2)));
    // Next turn it is no longer summoning sick.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let i = ability_index(&s, twin, "Destroy target creature with the same name");
    let lands = [
        s.find_on_battlefield(P0, &ISLAND).unwrap(),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    ];
    assert!(
        activate(
            &s,
            P0,
            twin,
            i,
            vec![Target::Object(cub)],
            Payment::tap(&lands)
        )
        .is_err(),
        "a different name"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            twin,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&lands),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Grimgrin, Corpse-Born: enters tapped and stays tapped; sacrificing
/// another creature untaps it; attacking destroys a creature.
#[test]
fn grimgrin_corpse_born_stays_tapped_and_kills_on_attack() {
    let s = Scenario::new()
        .hand(P0, &[GRIMGRIN_CORPSE_BORN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GRIMGRIN_CORPSE_BORN,
        vec![],
        Payment::from_pool(),
    ));
    let g = s.find_on_battlefield(P0, &GRIMGRIN_CORPSE_BORN).unwrap();
    assert!(s.object(g).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(g).unwrap().tapped, "doesn't untap");
    let i = ability_index(&s, g, "Untap Grimgrin");
    let s = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(!s.object(g).unwrap().tapped);
    assert_eq!(plus(&s, g), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIMGRIN_CORPSE_BORN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let g = s.find_on_battlefield(P0, &GRIMGRIN_CORPSE_BORN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[g], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(stats(&s, g), (Some(6), Some(6)));
}

/// Olivia Voldaren: pings and makes Vampires; steals Vampires while you
/// control her.
#[test]
fn olivia_voldaren_pings_and_steals_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[OLIVIA_VOLDAREN])
        .battlefield(P1, &[GRIZZLY_BEARS, ADANTO_VANGUARD])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 8)
        .build();
    let o = s.find_on_battlefield(P0, &OLIVIA_VOLDAREN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let vanguard = s.find_on_battlefield(P1, &ADANTO_VANGUARD).unwrap();
    assert!(s.has_keyword(o, Keyword::Flying));
    let ping = ability_index(&s, o, "1 damage to another target creature");
    assert!(
        activate(
            &s,
            P0,
            o,
            ping,
            vec![Target::Object(o)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            o,
            ping,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert!(characteristics_have_subtype(&s, bears, "Vampire"));
    assert_eq!(plus(&s, o), 1);
    let steal = ability_index(&s, o, "Gain control of target Vampire");
    let s = settle(
        &activate(
            &s,
            P0,
            o,
            steal,
            vec![Target::Object(vanguard)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(vanguard).unwrap().controller, P0);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(o)],
        Payment::from_pool(),
    ));
    let vanguard = s.find_on_battlefield(P1, &ADANTO_VANGUARD);
    assert!(vanguard.is_some(), "control ends when Olivia leaves");
}

fn characteristics_have_subtype(s: &GameState, id: ObjectId, subtype: &str) -> bool {
    s.characteristics(id).unwrap().has_subtype(subtype)
}
