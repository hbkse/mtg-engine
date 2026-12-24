//! Marvel's Spider-Man Eternal (SPE) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Lethal Protection: the graveyard target is optional, the creature isn't.
#[test]
fn lethal_protection_destroys_and_returns_up_to_one() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS, LIGHTNING_BOLT])
        .hand(P0, &[LETHAL_PROTECTION])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let both = play(&s, P0, &LETHAL_PROTECTION, vec![obj(bear), obj(lions)]);
    assert!(both.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(both.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let one = play(&s, P0, &LETHAL_PROTECTION, vec![obj(bear)]);
    assert!(one.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(one.player(P0).hand.is_empty());
    let refused =
        |targets| try_cast(&s, P0, &LETHAL_PROTECTION, targets, Payment::from_pool()).is_err();
    assert!(refused(vec![]));
    assert!(refused(vec![obj(bear), obj(bolt)]));
}

#[test]
fn symbiote_spawn_drains_two() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SYMBIOTE_SPAWN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let spawn = bf(&s, P0, &SYMBIOTE_SPAWN);
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![obj(spawn)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Venom grows for any other creature's death, and draws for a Villain's.
#[test]
fn venom_eddie_brock_feeds_on_deaths() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VENOM_EDDIE_BROCK, SYMBIOTE_SPAWN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .build();
    let venom = bf(&s, P0, &VENOM_EDDIE_BROCK);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![obj(bear)]));
    assert_eq!(counters(&s, venom), 1);
    assert_eq!(s.player(P0).hand.len(), 1, "no Villain");
    let spawn = bf(&s, P0, &SYMBIOTE_SPAWN);
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![obj(spawn)]));
    assert_eq!(counters(&s, venom), 2);
    assert_eq!(s.player(P0).hand.len(), 1, "the Bolt cast, a card drawn");
}
