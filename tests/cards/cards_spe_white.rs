//! Marvel's Spider-Man Eternal (SPE) white cards.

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
fn amateur_hero_gains_two_life() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AMATEUR_HERO])
        .build();
    let s = resolve_top(&play(&s, P0, &AMATEUR_HERO, vec![]));
    assert_eq!(s.player(P0).life, 22);
}

/// Amazing Alliance: life for the legendary attackers only, in one trigger.
#[test]
fn amazing_alliance_gains_life_per_legendary_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                AMAZING_ALLIANCE,
                ISAMARU_HOUND_OF_KONDA,
                MJ_RISING_STAR,
                BEAR_CUB,
            ],
        )
        .build();
    let (hound, mj, bear) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &MJ_RISING_STAR),
        bf(&s, P0, &BEAR_CUB),
    );
    assert_eq!(pt(&s, bear), (3, 3));
    let all = attack(&s, P0, &[hound, mj, bear], P1);
    assert_eq!(all.stack.len(), 1);
    let all = resolve_stack(&all);
    assert_eq!(all.player(P0).life, 22);
    // One life-gaining event: one counter on MJ.
    assert_eq!(counters(&all, mj), 1);
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
}

#[test]
fn spider_man_peter_parker_protects_a_creature_when_you_gain_life() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPIDER_MAN_PETER_PARKER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ANGELS_MERCY])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &BEAR_CUB))],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}
