//! Behaviour tests for the red Unlimited Edition (2ED) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0 attacks with Grizzly Bears and a Bear Cub; P1 blocks the Bears with
/// a Giant Spider; P0 has priority in the declare blockers step with {R}.
fn blocked() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[FALSE_ORDERS])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[bears, cub], P1));
    let s = block(&s, P1, spider, bears);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    (s, bears, cub, spider)
}

/// False Orders: "Remove target creature defending player controls from
/// combat. Creatures it was blocking that had become blocked by only that
/// creature this combat become unblocked. You may have it block an
/// attacking creature of your choice" (rules 506.4, 509.1h): the Spider
/// ends up blocking the Bear Cub; the Bears, unblocked, deal their damage
/// to the player.
#[test]
fn false_orders_moves_a_blocker_to_another_attacker() {
    let (s, bears, cub, spider) = blocked();
    assert_eq!(s.turn.step, Step::DeclareBlockers);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALSE_ORDERS,
        vec![Target::Object(spider)],
        Payment::tap(&[s.find_on_battlefield(P0, &MOUNTAIN).unwrap()]),
    ));
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![cub]);
    assert!(!s.object(bears).unwrap().blocked);
    assert!(s.object(cub).unwrap().blocked);
    assert_eq!(s.object(spider).unwrap().blocking, vec![cub]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

/// False Orders: "You may": declining leaves the Spider out of combat and
/// the Bears unblocked. "Cast this spell only during the declare blockers
/// step": refused in the declare attackers step.
#[test]
fn false_orders_may_decline_and_only_in_the_declare_blockers_step() {
    let (s, bears, _, spider) = blocked();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALSE_ORDERS,
        vec![Target::Object(spider)],
        Payment::tap(&[s.find_on_battlefield(P0, &MOUNTAIN).unwrap()]),
    ));
    let s = option(&s, P0, 0);
    assert!(!s.object(bears).unwrap().blocked);
    assert!(s.object(spider).unwrap().blocking.is_empty());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[FALSE_ORDERS])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let card = s.find_in_hand(P0, &FALSE_ORDERS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(spider)],
            Payment::tap(&[s.find_on_battlefield(P0, &MOUNTAIN).unwrap()])
        )
        .is_err()
    );
}

/// Raging River: the defender splits their ground creatures into left and
/// right; each attacker is given a side, and only that pile and creatures
/// with flying may block it.
#[test]
fn raging_river_splits_the_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGING_RIVER, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GIANT_SPIDER, LLANOWAR_ELVES, WIND_DRAKE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let drake = s.find_on_battlefield(P1, &WIND_DRAKE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bears, cub], P1));
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::SeparatePiles { cards, .. },
    }) = &s.pending
    else {
        panic!("P1 divides: {:?}", s.pending);
    };
    assert!(!cards.contains(&drake), "a flier is in no pile");
    // The Spider left, the Elves right; the Bears left, the Cub right.
    let s = choose(&s, P1, vec![spider]);
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 1);
    let s = to_declare_blockers(&s);
    let blocks = |b, a| try_declare_blocks(&s, P1, &[(b, a)]).is_ok();
    assert!(blocks(spider, bears) && !blocks(spider, cub));
    assert!(blocks(elves, cub) && !blocks(elves, bears));
    assert!(blocks(drake, bears) && blocks(drake, cub));
}
