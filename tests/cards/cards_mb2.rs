//! Behaviour tests for the cards of Mystery Booster 2: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().controller == player)
        .filter(|id| face_name(s, **id) == name)
        .count()
}

fn on(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

#[test]
fn mardu_outrider_needs_a_discard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MARDU_OUTRIDER])
        .build();
    let alone = try_cast(&s, P0, &MARDU_OUTRIDER, vec![], Payment::from_pool());
    assert!(alone.is_err());
    let s = Scenario::new().hand(P0, &[FOREST]).add_to(&s);
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = resolve_top(&try_cast(&s, P0, &MARDU_OUTRIDER, vec![], discard).unwrap());
    assert!(s.find_on_battlefield(P0, &MARDU_OUTRIDER).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn goblin_gang_leader_brings_two_goblins() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GOBLIN_GANG_LEADER])
        .build();
    let s = resolve_stack(&play(&s, P0, &GOBLIN_GANG_LEADER, vec![]));
    assert_eq!(named(&s, P0, "Goblin Token"), 2);
}

/// +0/+0 to +5/+0, attacking or blocking.
#[test]
fn velukan_dragon_rolls_as_it_attacks_or_blocks() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[VELUKAN_DRAGON])
            .build();
        let dragon = bf(&s, P0, &VELUKAN_DRAGON);
        let s = resolve_stack(&attack(&s, P0, &[dragon], P1));
        let (power, toughness) = pt(&s, dragon);
        assert_eq!(toughness, 5);
        seen.insert(power);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [5, 6, 7, 8, 9, 10]);
    // Another effect makes the result 7.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VELUKAN_DRAGON, NIGHT_SHIFT_OF_THE_LIVING_DEAD])
        .build();
    let dragon = bf(&s, P0, &VELUKAN_DRAGON);
    let s = resolve_top(&next_rolls(&attack(&s, P0, &[dragon], P1), 6, &[6]));
    let s = dice_answer(&s, |o| {
        matches!(
            o,
            mtg_engine::mechanics::dice::RollOption::Change { to: 7, .. }
        )
    });
    assert_eq!(pt(&s, dragon), (11, 5));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[VELUKAN_DRAGON])
        .build();
    let (bears, dragon) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &VELUKAN_DRAGON));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert_eq!(block(&s, P1, dragon, bears).stack.len(), 1);
}

#[test]
fn nalathni_dragon_burns_out_on_the_fourth_activation() {
    for (times, dies) in [(3, false), (4, true)] {
        let mut s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[NALATHNI_DRAGON])
            .unknown_library(P1, 3)
            .build();
        let dragon = bf(&s, P0, &NALATHNI_DRAGON);
        assert!(s.has_keyword(dragon, Keyword::Banding));
        for _ in 0..times {
            s = resolve_top(&use_ability(&s, P0, &NALATHNI_DRAGON, "{R}", vec![]).unwrap());
        }
        assert_eq!(pt(&s, dragon), (1 + times, 1));
        assert_eq!(on(&through_end_step(&s), dragon), !dies);
    }
}

/// `s`, its random numbers such that the next six-sided die comes up
/// `natural`.
fn rolling(s: &GameState, natural: u64) -> GameState {
    let seeds = (0..).map(mtg_engine::rng::Rng::new);
    let mut s = s.clone();
    s.rng = seeds
        .into_iter()
        .find(|rng| rng.clone().below(6) + 1 == natural)
        .unwrap();
    s
}

/// Comet with 5 loyalty, each way its die can come up.
#[test]
fn comet_does_what_the_die_says() {
    let s = Scenario::new()
        .battlefield(P0, &[COMET_STELLAR_PUP])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let comet = bf(&s, P0, &COMET_STELLAR_PUP);
    let loyalty = |s: &GameState| {
        let counters = &s.object(comet).unwrap().counters;
        counters.get(&CounterKind::Loyalty).copied()
    };
    let roll = |s: &GameState, natural| {
        let s = activate(s, P0, comet, 0, vec![], Payment::default()).unwrap();
        resolve_top(&rolling(&s, natural))
    };
    for natural in [1, 2] {
        let s = roll(&s, natural);
        assert_eq!(loyalty(&s), Some(7));
        let squirrels: Vec<ObjectId> = s
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| *id != comet)
            .collect();
        assert_eq!(squirrels.len(), 2);
        for id in squirrels {
            assert_eq!(pt(&s, id), (1, 1));
            assert!(s.has_keyword(id, Keyword::Haste));
        }
        assert!(activate(&s, P0, comet, 0, vec![], Payment::default()).is_err());
    }

    // The one card with mana value 2 or less.
    let three = roll(&s, 3);
    assert_eq!(loyalty(&three), Some(4));
    assert!(three.find_in_hand(P0, &GRIZZLY_BEARS).is_some());

    // The damage is dealt before the counters are removed.
    for natural in [4, 5] {
        let asked = roll(&s, natural);
        let face = option(&asked, P0, 0);
        assert_eq!(face.player(P1).life, 15);
        assert_eq!(loyalty(&face), Some(3));
        let giant = option(&asked, P0, 1);
        assert!(giant.find_on_battlefield(P1, &HILL_GIANT).is_none());
        assert_eq!(loyalty(&giant), Some(3));
        assert_eq!(option(&asked, P0, 2).player(P0).life, 15);
    }

    // Two more activations this turn, and two more again for another 6.
    let mut six = roll(&s, 6);
    assert_eq!(loyalty(&six), Some(6));
    for _ in 0..2 {
        six = roll(&six, 3);
    }
    assert!(activate(&six, P0, comet, 0, vec![], Payment::default()).is_err());
    let mut twice = roll(&roll(&s, 6), 6);
    for _ in 0..3 {
        twice = roll(&twice, 1);
    }
    assert!(activate(&twice, P0, comet, 0, vec![], Payment::default()).is_err());
}

/// The additional activations are Comet's alone.
#[test]
fn comet_gives_no_other_planeswalker_an_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[COMET_STELLAR_PUP, SAHEELI_FILIGREE_MASTER])
        .build();
    let comet = bf(&s, P0, &COMET_STELLAR_PUP);
    let saheeli = bf(&s, P0, &SAHEELI_FILIGREE_MASTER);
    let s = activate(&s, P0, comet, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&rolling(&s, 6));
    let s = resolve_top(&activate(&s, P0, saheeli, 1, vec![], Payment::default()).unwrap());
    assert!(activate(&s, P0, saheeli, 0, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, comet, 0, vec![], Payment::default()).is_ok());
}
