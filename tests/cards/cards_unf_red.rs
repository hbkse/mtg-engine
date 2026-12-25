//! Behaviour tests for the red cards of Unfinity (UNF): each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn circuits_act_makes_a_robot_for_each_different_result() {
    let s = Scenario::new()
        .hand(P0, &[CIRCUITS_ACT])
        .mana(P0, ManaType::Red, 3)
        .build();
    for (rolls, robots) in [([1, 4, 4], 2), ([3, 3, 3], 1), ([1, 2, 6], 3)] {
        let s = play(&next_rolls(&s, 6, &rolls), P0, &CIRCUITS_ACT, vec![]);
        let made: Vec<_> = s.permanents().collect();
        assert_eq!(made.len(), robots, "{rolls:?}");
        let robot = made[0].id;
        assert_eq!(pt(&s, robot), (1, 1));
        assert!(made[0].card.has_type(CardType::Artifact));
    }
}

/// From the graveyard only after a 6, for its mana cost, and then into exile.
#[test]
fn eelectrocute_comes_back_after_a_six() {
    let s = Scenario::new()
        .graveyard(P0, &[EELECTROCUTE])
        .battlefield(P0, &[ATOMWHEEL_ACROBATS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let acrobats = bf(&s, P0, &ATOMWHEEL_ACROBATS);
    let i = ability_index(&s, acrobats, "{2}{G}");
    let roll = |n| {
        let pay = Payment::from_pool();
        let s = activate(&s, P0, acrobats, i, vec![], pay).unwrap();
        resolve_stack(&next_rolls(&s, 6, &[n]))
    };
    let card = |s: &GameState| s.find_in_graveyard(P0, &EELECTROCUTE).unwrap();
    let at = || vec![Target::Player(P1)];
    let five = roll(5);
    assert!(cast_from(&five, P0, card(&five), at(), Payment::from_pool()).is_err());
    let six = roll(6);
    let mut broke = six.clone();
    broke.players[0].mana_pool = ManaPool::default();
    assert!(cast_from(&broke, P0, card(&six), at(), free()).is_err());
    assert!(cast_from(&broke, P0, card(&six), at(), Payment::from_pool()).is_err());
    let six = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&six);
    let s = resolve_top(&cast_from(&six, P0, card(&six), at(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &EELECTROCUTE);
}

#[test]
fn eelectrocute_cast_from_hand_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[EELECTROCUTE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = play(&s, P0, &EELECTROCUTE, vec![Target::Player(P1)]);
    assert!(s.find_in_graveyard(P0, &EELECTROCUTE).is_some());
}

#[test]
fn non_human_cannonball_hits_you_on_a_low_roll() {
    let s = Scenario::new()
        .battlefield(P0, &[NON_HUMAN_CANNONBALL])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ball = bf(&s, P0, &NON_HUMAN_CANNONBALL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ball)],
        Payment::from_pool(),
    ));
    for (result, life) in [(1, 19), (4, 16), (5, 20)] {
        let s = resolve_top(&next_rolls(&s, 6, &[result]));
        assert_eq!(s.player(P0).life, life, "rolled {result}");
    }
}

/// Any Robot, itself included.
#[test]
fn one_clown_band_plays_for_robots() {
    let s = Scenario::new()
        .battlefield(P0, &[ONE_CLOWN_BAND])
        .battlefield(P1, &[GRIZZLY_BEARS, CELEBR_8000])
        .mana(P0, ManaType::Red, 3)
        .build();
    let band = bf(&s, P0, &ONE_CLOWN_BAND);
    let pump = |target: ObjectId| {
        let target = vec![Target::Object(target)];
        activate(&s, P0, band, 0, target, Payment::from_pool())
    };
    assert!(pump(bf(&s, P1, &GRIZZLY_BEARS)).is_err());
    let robot = bf(&s, P1, &CELEBR_8000);
    assert_eq!(pt(&resolve_top(&pump(robot).unwrap()), robot), (5, 3));
    let s = resolve_top(&pump(band).unwrap());
    assert_eq!(pt(&s, band), (3, 3));
    assert_eq!(pt(&to_next_turn(&s), band), (1, 3));
}

/// Three dice at once trigger it three times; revealing for one of them uses
/// it up, whatever comes of it; only a card cheaper than that result may be
/// exiled, and then played this turn.
#[test]
fn priority_boarding_reveals_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIORITY_BOARDING, FOREST, FOREST])
        .hand(P0, &[CIRCUITS_ACT])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let rolled = |naturals: &[u64]| play(&next_rolls(&s, 6, naturals), P0, &CIRCUITS_ACT, vec![]);
    let s3 = rolled(&[3, 3, 3]);
    assert_eq!(s3.stack.len(), 3);
    let s = option(&resolve_top(&s3), P0, 1);
    // The reflexive trigger, above the other two.
    assert_eq!(s.stack.len(), 3);
    let s = option(&resolve_top(&s), P0, 1);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_stack(&s);
    assert_eq!(s.pending, None, "once each turn");
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::tap(&lands)).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Mana value 2 isn't less than 2: revealed, and that's all.
    let s2 = option(&resolve_top(&rolled(&[2, 2, 2])), P0, 1);
    let s2 = resolve_stack(&s2);
    assert_eq!((s2.pending.clone(), s2.exile.len()), (None, 0));
    assert_eq!(s2.player(P0).library.len(), 2);
    // Declined, the next may still reveal.
    let s = option(&resolve_top(&s3), P0, 0);
    assert!(resolve_top(&s).pending.is_some());
}

/// The dice of the second mode come first, then a trigger with as many
/// targets as the result.
#[test]
fn slight_malfunction_hits_up_to_the_result() {
    let s = Scenario::new()
        .hand(P0, &[SLIGHT_MALFUNCTION])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB, ORNITHOPTER])
        .build();
    let on = |c: OracleId| Target::Object(bf(&s, P1, &c));
    let target = vec![on(ORNITHOPTER)];
    let pay = Payment::from_pool();
    let broken = cast_mode(&s, P0, &SLIGHT_MALFUNCTION, target, pay.clone(), Some(0));
    assert!(
        resolve_top(&broken)
            .find_in_graveyard(P1, &ORNITHOPTER)
            .is_some()
    );
    let s2 = cast_mode(&s, P0, &SLIGHT_MALFUNCTION, vec![], pay, Some(1));
    let s2 = resolve_top(&next_rolls(&s2, 6, &[2]));
    assert!(matches!(s2.pending, Some(Decision::TriggerTargets { .. })));
    let three = vec![on(GRIZZLY_BEARS), on(HILL_GIANT), on(BEAR_CUB)];
    let action = |targets| GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    assert!(apply(&s2, action(three.clone()), &ApplyFlags::NONE).is_err());
    let s2 = resolve_top(&choose_targets(&s2, P0, three[..2].to_vec()));
    let damage = |c| s2.object(bf(&s2, P1, &c)).unwrap().damage;
    assert_eq!(
        (damage(GRIZZLY_BEARS), damage(HILL_GIANT), damage(BEAR_CUB)),
        (1, 1, 0)
    );
}
