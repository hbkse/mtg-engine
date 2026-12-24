//! Behaviour tests for the black Commander 2011 (CMD) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dread Cacodemon cast from hand: their creatures die, your others are
/// tapped, and it isn't.
#[test]
fn dread_cacodemon_cast_from_hand() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DREAD_CACODEMON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .build();
    let s = resolve_stack(&play(&s, P0, &DREAD_CACODEMON, vec![]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(!s.object(bf(&s, P0, &DREAD_CACODEMON)).unwrap().tapped);
}

/// Dread Cacodemon put onto the battlefield does nothing.
#[test]
fn dread_cacodemon_reanimated() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[DREAD_CACODEMON])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let demon = s.find_in_graveyard(P0, &DREAD_CACODEMON).unwrap();
    let s = resolve_stack(&play(&s, P0, &REANIMATE, vec![Target::Object(demon)]));
    assert!(s.find_on_battlefield(P0, &DREAD_CACODEMON).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Sewer Nemesis: as big as the chosen player's graveyard, and that player
/// mills a card for each spell they cast.
#[test]
fn sewer_nemesis_grows_with_the_chosen_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SEWER_NEMESIS, GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[FOREST, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &SEWER_NEMESIS, vec![]);
    let Some(Decision::ChoosePlayer { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    let choose_player = |p: PlayerId| {
        let at = candidates.iter().position(|c| *c == p).unwrap();
        option(&s, P0, at)
    };
    let theirs = choose_player(P1);
    let nemesis = bf(&theirs, P0, &SEWER_NEMESIS);
    assert_eq!(pt(&theirs, nemesis), (2, 2));
    // You cast a spell: you aren't the chosen player.
    let theirs = cast(&theirs, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(theirs.stack.len(), 1);

    let mine = choose_player(P0);
    let nemesis = bf(&mine, P0, &SEWER_NEMESIS);
    assert_eq!(pt(&mine, nemesis), (1, 1));
    let mine = cast(&mine, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(mine.stack.len(), 2);
    let mine = resolve_top(&mine);
    assert_eq!(pt(&mine, nemesis), (2, 2));
    assert_eq!(mine.player(P0).library.len(), 4);
}

/// Scythe Specter: the opponent chooses what to discard and loses life equal
/// to its mana value; with an empty hand, nothing.
#[test]
fn scythe_specter_costs_the_discarded_cards_mana_value() {
    let hit = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SCYTHE_SPECTER])
            .hand(P1, hand)
            .build();
        resolve_top(&hit_unblocked(&s, bf(&s, P0, &SCYTHE_SPECTER)))
    };
    let s = hit(&[HILL_GIANT, FOREST]);
    let (giant, forest) = (
        s.find_in_hand(P1, &HILL_GIANT).unwrap(),
        s.find_in_hand(P1, &FOREST).unwrap(),
    );
    assert_eq!(choose(&s, P1, vec![giant]).player(P1).life, 12);
    assert_eq!(choose(&s, P1, vec![forest]).player(P1).life, 16);
    assert_eq!(hit(&[]).player(P1).life, 16);
}

/// Vow of Malice: +2/+2, intimidate, and no attack on the Aura's controller.
#[test]
fn vow_of_malice_gives_intimidate() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &VOW_OF_MALICE, P1, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Intimidate));
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
}

/// Shared Trauma: each player mills the total.
#[test]
fn shared_trauma_mills_the_total_from_each_player() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[SHARED_TRAUMA])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = play(&s, P0, &SHARED_TRAUMA, vec![]);
    let s = pay(&s, P0, Some(Payment::from_pool().times(4)));
    let s = pay(&s, P1, Some(Payment::from_pool().times(1)));
    assert_eq!([P0, P1].map(|p| s.player(p).library.len()), [5, 5]);
}

/// Syphon Flesh: the other player chooses the creature; a Zombie only if one
/// was sacrificed.
#[test]
fn syphon_flesh_turns_a_creature_into_a_zombie() {
    let cast_against = |creatures: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[SYPHON_FLESH])
            .battlefield(P0, &[AIR_ELEMENTAL])
            .battlefield(P1, creatures)
            .build();
        play(&s, P0, &SYPHON_FLESH, vec![])
    };
    let s = cast_against(&[GRIZZLY_BEARS, HILL_GIANT]);
    let s = choose(&s, P1, vec![bf(&s, P1, &GRIZZLY_BEARS)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    let zombie = s.permanents_controlled_by(P0)[1];
    assert_eq!(pt(&s, zombie), (2, 2));
    let none = cast_against(&[]);
    assert_eq!(none.permanents_controlled_by(P0).len(), 1);
}
