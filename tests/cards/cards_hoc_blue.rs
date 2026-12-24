//! Behaviour tests for the blue cards of the Hobbit Eternal set
//! (HOC): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or something is asked.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Bilbo's Burglaring: up to one target artifact the opponent controls, for
/// good.
#[test]
fn bilbos_burglaring_takes_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[BILBOS_BURGLARING])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[BONESPLITTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P1, 3)
        .build();
    let at = |id: ObjectId| {
        try_cast(
            &s,
            P0,
            &BILBOS_BURGLARING,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(at(bf(&s, P0, &SOL_RING)).is_err());
    assert!(at(bf(&s, P1, &GRIZZLY_BEARS)).is_err());
    let taken = resolve_top(&at(bf(&s, P1, &BONESPLITTER)).unwrap());
    assert!(taken.find_on_battlefield(P0, &BONESPLITTER).is_some());
    let later = advance_until(&taken, |s| {
        s.turn.active_player == P1 && s.priority.is_some()
    });
    assert!(later.find_on_battlefield(P0, &BONESPLITTER).is_some());
    let none = resolve_top(&cast(
        &s,
        P0,
        &BILBOS_BURGLARING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &BONESPLITTER).is_some());
}

/// Gandalf, Shadow's Foe: up to three lands of yours blink, back tapped, and
/// each triggers landfall: a card and a counter.
#[test]
fn gandalf_shadows_foe_blinks_lands_and_draws_for_each() {
    let s = Scenario::new()
        .hand(P0, &[GANDALF_SHADOWS_FOE])
        .battlefield(P0, &[ISLAND, FOREST, ISLAND, SOL_RING])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 7)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GANDALF_SHADOWS_FOE,
        vec![],
        Payment::from_pool(),
    ));
    let gandalf = bf(&s, P0, &GANDALF_SHADOWS_FOE);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let forest = bf(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bf(&s, P1, &ISLAND))],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "lands you control"
    );
    let two = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(islands[0]), Target::Object(forest)],
    ));
    assert_eq!(two.player(P0).hand.len(), 2);
    assert_eq!(plus_counters(&two, gandalf), 2);
    assert!(two.object(bf(&two, P0, &FOREST)).unwrap().tapped);
    assert!(!two.object(islands[1]).unwrap().tapped, "not chosen");
    assert!(
        two.object(islands[0])
            .is_none_or(|o| o.zone != Zone::Battlefield)
    );
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).hand.len(), 0);
}
