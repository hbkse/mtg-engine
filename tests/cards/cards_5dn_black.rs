//! Behaviour tests for the black Fifth Dawn (5DN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Endless Whispers: the dead creature goes to the opponent its controller
/// chose, at the next end step.
#[test]
fn endless_whispers_passes_the_dead_on() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDLESS_WHISPERS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = resolve_top(&go(&s, P0, &MURDER, vec![giant]));
    let s = if s.pending.is_some() {
        choose_targets(&s, P1, vec![Target::Player(P0)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(!has(&s, P0, &HILL_GIANT));
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(has(&s, P0, &HILL_GIANT));
}

/// Plunge into Darkness: the life paid is the number of cards seen; one is
/// kept and the rest exiled.
#[test]
fn plunge_into_darkness_looks_as_deep_as_you_pay() {
    let s = Scenario::new()
        .hand(P0, &[PLUNGE_INTO_DARKNESS])
        .library(P0, &[FOREST, HILL_GIANT, SWAMP, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &PLUNGE_INTO_DARKNESS,
        vec![],
        Payment::from_pool(),
        Some(1),
    );
    let s = option(&resolve_top(&s), P0, 3);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 17);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!((s.exile.len(), s.player(P0).library.len()), (2, 1));
}

/// Vicious Betrayal: +2/+2 for each creature sacrificed.
#[test]
fn vicious_betrayal_grows_by_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER, HILL_GIANT])
        .hand(P0, &[VICIOUS_BETRAYAL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let paid = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(on(&s, P0, &GRIZZLY_BEARS)),
            AdditionalCost::Sacrifice(on(&s, P0, &ORNITHOPTER)),
        ],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &VICIOUS_BETRAYAL,
        vec![Target::Object(giant)],
        paid,
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(7), Some(7)));
}
