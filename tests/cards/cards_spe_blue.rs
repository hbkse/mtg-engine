//! Marvel's Spider-Man Eternal (SPE) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn alchemax_slayer_bots_tap_and_stun() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ALCHEMAX_SLAYER_BOTS])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &ALCHEMAX_SLAYER_BOTS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let bear = s.object(bear).unwrap();
    assert!(bear.tapped);
    assert_eq!(bear.counter(&CounterKind::Named("stun".into())), 1);
}

#[test]
fn future_flight_draws_two_and_lifts() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FUTURE_FLIGHT])
        .unknown_library(P0, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&play(&s, P0, &FUTURE_FLIGHT, vec![obj(bear)]));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(pt(&s, bear), (4, 2));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Lyla triggers for each card drawn, and may target any creature.
#[test]
fn lyla_holographic_assistant_puts_a_counter_per_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LYLA_HOLOGRAPHIC_ASSISTANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 3)
        .build();
    let lyla = bf(&s, P0, &LYLA_HOLOGRAPHIC_ASSISTANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &DIVINATION, vec![]);
    let s = choose_targets(&s, P0, vec![obj(lyla)]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(counters(&s, lyla), 1);
    assert_eq!(counters(&s, bear), 1);
}

#[test]
fn spider_man_2099_bounces_up_to_one_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SPIDER_MAN_2099_MIGUEL_OHARA])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &SPIDER_MAN_2099_MIGUEL_OHARA, vec![]);
    let bounced = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(bounced.find_in_hand(P1, &BEAR_CUB).is_some());
    let kept = resolve_stack(&choose_targets(&s, P0, vec![]));
    bf(&kept, P1, &BEAR_CUB);
}

#[test]
fn spider_man_2099_draws_once_for_all_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_MAN_2099_MIGUEL_OHARA, BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let team = [
        bf(&s, P0, &SPIDER_MAN_2099_MIGUEL_OHARA),
        bf(&s, P0, &BEAR_CUB),
    ];
    let s = attack(&to_declare_attackers(&s), P0, &team, P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
}
