//! Behaviour tests for the green Visions (VIS) cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// City of Solitude: on another player's turn no spell and no ability, mana
/// abilities included.
#[test]
fn city_of_solitude_leaves_everyone_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[CITY_OF_SOLITUDE, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let land = |p| s.find_on_battlefield(p, &MOUNTAIN).unwrap();
    let tap = |s: &GameState, p| activate(s, p, land(p), 0, vec![], Payment::default());
    let shock = |s: &GameState, p, at| {
        let payment = Payment::tap(&[land(p)]);
        try_cast(s, p, &SHOCK, vec![Target::Player(at)], payment)
    };
    assert!(tap(&s, P0).is_ok() && shock(&s, P0, P1).is_ok());
    let passed = act(&s, GameAction::pass(P0));
    assert!(tap(&passed, P1).is_err() && shock(&passed, P1, P0).is_err());
    let theirs = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(tap(&theirs, P1).is_ok() && shock(&theirs, P1, P0).is_ok());
    let passed = act(&theirs, GameAction::pass(P1));
    assert!(tap(&passed, P0).is_err() && shock(&passed, P0, P1).is_err());
}

/// Lichenthrope: damage becomes -1/-1 counters, one of which goes at your
/// upkeep.
#[test]
fn lichenthrope_withers_and_regrows() {
    let s = Scenario::new()
        .battlefield(P0, &[LICHENTHROPE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let it = s.find_on_battlefield(P0, &LICHENTHROPE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (s.toughness(it), s.object(it).unwrap().damage),
        (Some(2), 0)
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!((s.power(it), s.toughness(it)), (Some(3), Some(3)));
}

/// Emerald Charm's three modes.
#[test]
fn emerald_charm_modes() {
    let s = pool_for(Scenario::new(), P0, "{G}")
        .hand(P0, &[EMERALD_CHARM])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[AIR_ELEMENTAL, GLORIOUS_ANTHEM])
        .attached(P1, &HOLY_STRENGTH, P1, &AIR_ELEMENTAL)
        .build();
    let find = |p, c: &OracleId| Target::Object(s.find_on_battlefield(p, c).unwrap());
    let go = |mode, target| {
        let card = s.find_in_hand(P0, &EMERALD_CHARM).unwrap();
        let action = GameAction::cast(P0, card)
            .targets(vec![target])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build();
        apply(&s, action, &ApplyFlags::NONE).map(|s| resolve_top(&s))
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        !go(0, Target::Object(forest))
            .unwrap()
            .object(forest)
            .unwrap()
            .tapped
    );
    assert!(go(1, find(P1, &HOLY_STRENGTH)).is_err());
    let gone = go(1, find(P1, &GLORIOUS_ANTHEM)).unwrap();
    assert!(gone.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    let grounded = go(2, find(P1, &AIR_ELEMENTAL)).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(!grounded.has_keyword(air, Keyword::Flying));
}
