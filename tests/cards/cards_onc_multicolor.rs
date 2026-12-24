//! Behaviour tests for the multicolor cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn ixhel_exiles_a_corrupted_opponents_card_for_you_to_play() {
    let end = |poison| {
        let mut s = Scenario::new()
            .battlefield(P0, &[IXHEL_SCION_OF_ATRAXA, MOUNTAIN, MOUNTAIN])
            .library(P0, &[FOREST; 5])
            .library(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
            .build();
        s.player_mut(P1).set_poison(poison);
        through_end_step(&s)
    };
    assert!(end(2).exile.is_empty());
    let s = end(3);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(!s.view_for(P0).object(bears).unwrap().card.unknown);
    assert!(s.view_for(P1).object(bears).unwrap().card.unknown);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let play = |s: &GameState| cast_from(s, P0, bears, vec![], Payment::tap(&mountains));
    assert!(play(&s).is_err(), "at its own time");
    // Your next turn, with red mana for {1}{G}.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&play(&s).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn neyali_exiles_a_card_playable_on_turns_a_token_attacked() {
    let s = Scenario::new()
        .hand(P0, &[RAISE_THE_ALARM])
        .battlefield(P0, &[NEYALI_SUNS_VANGUARD, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST, SOL_RING, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST; 6])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(&s, P0, &RAISE_THE_ALARM, vec![], Payment::tap(&plains[..2]));
    let s = resolve_top(&s);
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // This turn a nontoken attacks: nothing.
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert!(s.stack.is_empty());
    // The next: both tokens, one trigger.
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = attack(&to_declare_attackers(&s), P0, &soldiers, P1);
    assert_eq!(s.stack.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::DoubleStrike));
    let s = resolve_top(&s);
    let ring = exiled(&s, &SOL_RING);
    let land = &plains[..1];
    let play = |s: &GameState| cast_from(s, P0, ring, vec![], Payment::tap(land));
    // Main phase of a turn a token attacked.
    let after = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(play(&after).is_ok());
    // Two turns on, before any token attacks and after.
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    assert!(play(&s).is_err(), "no token attacked this turn");
    let s = attack(&to_declare_attackers(&s), P0, &soldiers[..1], P1);
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&play(&s).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

#[test]
fn otharri_brings_one_more_rebel_each_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OTHARRI_SUNS_GLORY])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let rebels = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let phoenix = bf(&s, P0, &OTHARRI_SUNS_GLORY);
    let s = resolve_top(&attack(&s, P0, &[phoenix], P1));
    let first = rebels(&s);
    assert_eq!(first.len(), 1);
    assert!(s.object(first[0]).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 15));
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[phoenix], P1));
    assert_eq!(rebels(&s).len(), 3, "two experience counters");
}

#[test]
fn otharri_returns_tapped_by_tapping_a_rebel() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NEYALI_SUNS_VANGUARD, GRIZZLY_BEARS])
            .graveyard(P0, &[OTHARRI_SUNS_GLORY]),
        P0,
        "{2}{R}{W}",
    )
    .build();
    let phoenix = s.player(P0).graveyard[0];
    let i = ability_index(&s, phoenix, "Return this card");
    let back = |rebel| activate(&s, P0, phoenix, i, vec![], tapping(&[rebel]));
    assert!(back(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&back(bf(&s, P0, &NEYALI_SUNS_VANGUARD)).unwrap());
    let phoenix = bf(&s, P0, &OTHARRI_SUNS_GLORY);
    assert!(s.object(phoenix).unwrap().tapped);
}

#[test]
fn vishgraz_makes_three_mites_and_grows_with_their_poison() {
    let (mut s, insect) = cast_creature(&VISHGRAZ_THE_DOOMHIVE, "{2}{W}{B}{G}");
    let mites = s
        .permanents()
        .filter(|o| o.card.name == "Phyrexian Mite Token")
        .count();
    assert_eq!(mites, 3);
    assert_eq!(pt(&s, insect), (3, 3));
    s.player_mut(P0).set_poison(4);
    s.player_mut(P1).set_poison(2);
    assert_eq!(pt(&s, insect), (5, 5), "your own don't count");
}
