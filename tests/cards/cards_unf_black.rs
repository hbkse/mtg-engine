//! Behaviour tests for the black cards of Unfinity (UNF): each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mechanics::dice::RollOption;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Casts Vegetation Abomination's roll: `naturals` for "roll a six-sided
/// die. You gain life equal to the result".
fn roll_for_life(s: &GameState, natural: u64) -> GameState {
    let plant = bf(s, P0, &VEGETATION_ABOMINATION);
    let i = ability_index(s, plant, "Roll a six-sided die");
    let s = activate(s, P0, plant, i, vec![], Payment::default()).unwrap();
    resolve_top(&next_rolls(&s, 6, &[natural]))
}

/// 3 or less is lost; 4 or more isn't.
#[test]
fn dissatisfied_customer_costs_life_on_a_low_roll() {
    let s = Scenario::new()
        .hand(P0, &[DISSATISFIED_CUSTOMER])
        .mana(P0, ManaType::Black, 3)
        .build();
    for (result, life) in [(1, 19), (3, 17), (4, 20), (6, 20)] {
        let s = play(&s, P0, &DISSATISFIED_CUSTOMER, vec![]);
        let s = resolve_stack(&next_rolls(&s, 6, &[result]));
        assert_eq!(s.player(P0).life, life, "rolled {result}");
    }
    let s = play(&s, P0, &DISSATISFIED_CUSTOMER, vec![]);
    let id = bf(&s, P0, &DISSATISFIED_CUSTOMER);
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Haste));
}

/// One life makes a 5 a 6, which makes a Zombie; once each turn.
#[test]
fn night_shift_of_the_living_dead_turns_a_five_into_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHT_SHIFT_OF_THE_LIVING_DEAD])
        .battlefield(P0, &[VEGETATION_ABOMINATION, VEGETATION_ABOMINATION])
        .build();
    let zombies = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Zombie Employee Token")
            .count()
    };
    let asked = roll_for_life(&s, 5);
    let up = dice_answer(&asked, |o| {
        matches!(
            o,
            RollOption::Change {
                result: 5,
                to: 6,
                ..
            }
        )
    });
    let up = resolve_stack(&up);
    assert_eq!((zombies(&up), up.player(P0).life), (1, 25), "20 - 1 + 6");
    let again = roll_for_life(&up, 5);
    assert_eq!(again.pending, None, "only once each turn");
    assert_eq!(resolve_stack(&again).player(P0).life, 30);
    let kept = resolve_stack(&dice_answer(&asked, |o| *o == RollOption::Keep));
    assert_eq!((zombies(&kept), kept.player(P0).life), (0, 25));
    // Keeping one result doesn't use it up; a 6 made a 7 isn't a 6.
    let s = dice_answer(&roll_for_life(&kept, 6), |o| {
        matches!(o, RollOption::Change { to: 7, .. })
    });
    let s = resolve_stack(&s);
    assert_eq!((zombies(&s), s.player(P0).life), (0, 31));
}

/// Each result does what its line says; 7 does nothing.
#[test]
fn six_sided_die_has_six_sides() {
    let s = Scenario::new()
        .hand(P0, &[SIX_SIDED_DIE])
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[XENOSQUIRRELS])
        .battlefield(P1, &[CRAW_WURM])
        .counters(P0, &XENOSQUIRRELS, CounterKind::PlusOnePlusOne, 2)
        .build();
    let wurm = bf(&s, P1, &CRAW_WURM);
    let result = |n: u64| {
        let s = cast(
            &s,
            P0,
            &SIX_SIDED_DIE,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        );
        resolve_top(&next_rolls(&s, 6, &[n]))
    };
    let kept = |n| dice_answer(&result(n), |o| *o == RollOption::Keep);
    assert_eq!(pt(&kept(1), wurm), (6, 1));
    assert_eq!(pt(&kept(2), wurm), (4, 2));
    let three = kept(3);
    assert_eq!(three.object(wurm).unwrap().damage, 3);
    assert_eq!(three.player(P0).life, 23);
    assert!(kept(4).find_in_graveyard(P1, &CRAW_WURM).is_some(), "2/0");
    assert!(kept(5).find_in_graveyard(P1, &CRAW_WURM).is_some());
    exiled(&kept(6), &CRAW_WURM);
    let seven = dice_answer(&result(6), |o| {
        matches!(o, RollOption::Change { to: 7, .. })
    });
    assert_eq!(pt(&seven, wurm), (6, 4));
}

/// Enters with two counters, and trades one for each change: up to one for
/// each die by one of them.
#[test]
fn xenosquirrels_nudge_a_roll_for_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[XENOSQUIRRELS])
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[VEGETATION_ABOMINATION])
        .build();
    let s = play(&s, P0, &XENOSQUIRRELS, vec![]);
    let squirrels = bf(&s, P0, &XENOSQUIRRELS);
    assert_eq!((counters(&s, squirrels), pt(&s, squirrels)), (2, (2, 2)));
    let s = roll_for_life(&s, 1);
    let s = dice_answer(&s, |o| matches!(o, RollOption::Change { to: 0, .. }));
    assert_eq!(s.pending, None);
    assert_eq!(s.player(P0).life, 20, "a result of 0");
    assert_eq!(counters(&s, squirrels), 1);
}
