//! Marvel's Spider-Man Eternal (SPE) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Double Trouble: each creature you control gets +X/+0, X its own power.
#[test]
fn double_trouble_doubles_each_creatures_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DOUBLE_TROUBLE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = play(&s, P0, &DOUBLE_TROUBLE, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (6, 3));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (6, 3));
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (4, 4));
}

/// Ghost-Spider, Gwen Stacy: damage to the defending player for each
/// attacking creature, counted as the ability resolves.
#[test]
fn ghost_spider_counts_attackers_as_it_resolves() {
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .hand(P0, &[MURDER])
        .battlefield(
            P0,
            &[
                GHOST_SPIDER_GWEN_STACY,
                GRIZZLY_BEARS,
                HILL_GIANT,
                SERRA_ANGEL,
            ],
        )
        .build();
    let gwen = bf(&s, P0, &GHOST_SPIDER_GWEN_STACY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(gwen, Keyword::Menace));
    let s = attack(&s, P0, &[gwen, bears, giant], P1);
    assert_eq!(resolve_top(&s).player(P1).life, 17);
    let s = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// The Mary Janes: {1} less for each creature that attacked this turn.
#[test]
fn the_mary_janes_cost_less_after_an_attack() {
    let s = Scenario::new()
        .hand(P0, &[THE_MARY_JANES])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN, MOUNTAIN])
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let two = || Payment::tap(&lands);
    assert!(try_cast(&s, P0, &THE_MARY_JANES, vec![], two()).is_err());
    let after = |attackers: &[ObjectId]| {
        let s = attack(&to_declare_attackers(&s), P0, attackers, P1);
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    };
    assert!(try_cast(&after(&[bears]), P0, &THE_MARY_JANES, vec![], two()).is_err());
    let s = after(&[bears, giant]);
    let s = resolve_top(&cast(&s, P0, &THE_MARY_JANES, vec![], two()));
    assert!(s.has_keyword(bf(&s, P0, &THE_MARY_JANES), Keyword::Menace));
}

/// Rampaging Classmate: +1/+0 for each other attacking creature.
#[test]
fn rampaging_classmate_joins_the_pack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[RAMPAGING_CLASSMATE, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL],
        )
        .build();
    let classmate = bf(&s, P0, &RAMPAGING_CLASSMATE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let alone = resolve_top(&attack(&s, P0, &[classmate], P1));
    assert_eq!(pt(&alone, classmate), (3, 2));
    let three = resolve_top(&attack(&s, P0, &[classmate, bears, giant], P1));
    assert_eq!(pt(&three, classmate), (5, 2));
    assert_eq!(pt(&three, bears), (2, 2));
}

fn bombs(fuse: u32, hand: &[OracleId]) -> GameState {
    plenty(Scenario::new(), P0)
        .battlefield(P0, &[PUMPKIN_BOMBS])
        .counters(P0, &PUMPKIN_BOMBS, CounterKind::Named("fuse".into()), fuse)
        .hand(P0, hand)
        .unknown_library(P0, 5)
        .build()
}

fn light(s: &GameState, discards: &[ObjectId]) -> Result<GameState, InvalidAction> {
    let bombs = bf(s, P0, &PUMPKIN_BOMBS);
    let i = ability_index(s, bombs, "Discard two");
    let payment = Payment {
        additional: discards
            .iter()
            .map(|c| AdditionalCost::Discard(*c))
            .collect(),
        ..Payment::default()
    };
    activate(s, P0, bombs, i, vec![Target::Player(P1)], payment)
}

/// Pumpkin Bombs: discard two, draw three, one more fuse counter, that much
/// damage, and the opponent has it.
#[test]
fn pumpkin_bombs_are_passed_to_the_opponent() {
    let s = bombs(2, &[ISLAND]);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(light(&s, &[island]).is_err(), "two cards are the cost");
    let s = bombs(2, &[ISLAND, FOREST]);
    let hand = s.player(P0).hand.clone();
    let s = light(&s, &hand).unwrap();
    assert!(s.player(P0).hand.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).life, 17);
    let bombs = bf(&s, P1, &PUMPKIN_BOMBS);
    let bombs = s.object(bombs).unwrap();
    assert_eq!(bombs.counter(&CounterKind::Named("fuse".into())), 3);
    assert!(bombs.tapped);
}

/// Pumpkin Bombs gone before the ability resolves: the fuse counters it last
/// had are the damage.
#[test]
fn pumpkin_bombs_remember_their_fuse() {
    let s = bombs(2, &[ISLAND, FOREST, SHATTER]);
    let discards = [
        s.find_in_hand(P0, &ISLAND).unwrap(),
        s.find_in_hand(P0, &FOREST).unwrap(),
    ];
    let bombs = bf(&s, P0, &PUMPKIN_BOMBS);
    let s = light(&s, &discards).unwrap();
    let s = play(&s, P0, &SHATTER, vec![Target::Object(bombs)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 3);
}
