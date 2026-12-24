//! Behaviour tests for the black cards of Commander 2016 (C16): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// You play from your graveyard, and what would go there is exiled, a token
/// excepted.
#[test]
fn magus_of_the_will_replays_the_graveyard_once() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAGUS_OF_THE_WILL, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .graveyard(P0, &[SHOCK, FOREST])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let face = || vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, face(), Payment::from_pool()).is_err());
    let s = use_ability(&s, P0, &MAGUS_OF_THE_WILL, "Exile this creature", vec![]).unwrap();
    exiled(&s, &MAGUS_OF_THE_WILL);
    let s = resolve_top(&s);
    let s = resolve_top(&cast_from(&s, P0, shock, face(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &SHOCK);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    bf(&s, P0, &FOREST);
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, face(), Payment::from_pool()).is_err());
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &MURDER, vec![bears]);
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &MURDER);
}

/// A counter for each spell the enchanted player casts, nobody else's.
#[test]
fn curse_of_vengeance_counts_the_enchanted_players_spells() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[CURSE_OF_VENGEANCE, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .life(P1, 1)
        .build();
    let s = play(&s, P0, &CURSE_OF_VENGEANCE, vec![Target::Player(P1)]);
    let curse = bf(&s, P0, &CURSE_OF_VENGEANCE);
    let spite = |s: &GameState| {
        let kind = CounterKind::Named("spite".into());
        s.object(curse).unwrap().counter(&kind)
    };
    let shock = |s: &GameState, from: PlayerId, to: PlayerId| {
        cast(
            s,
            from,
            &SHOCK,
            vec![Target::Player(to)],
            Payment::from_pool(),
        )
    };
    let mine = shock(&s, P0, P0);
    assert_eq!(mine.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = shock(&s, P1, P0);
    let s = resolve_top(&s);
    assert_eq!(spite(&s), 1, "before the spell resolves");
    let s = resolve_top(&s);
    // The player losing ends a two-player game (104.2a).
    let s = resolve_top(&shock(&s, P0, P1));
    assert!(s.is_finished());
}

/// Both creatures or neither can be chosen; {4}{B} against one opponent.
#[test]
fn curtains_call_destroys_two_creatures() {
    let with = |generic: u32, both: bool| {
        let s = Scenario::new()
            .hand(P0, &[CURTAINS_CALL])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        let mut targets = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
        if both {
            targets.push(Target::Object(bf(&s, P1, &GRIZZLY_BEARS)));
        }
        try_cast(&s, P0, &CURTAINS_CALL, targets, Payment::from_pool())
    };
    assert!(with(3, true).is_err());
    assert!(with(4, false).is_err());
    let s = resolve_top(&with(4, true).unwrap());
    assert_eq!(s.permanents().count(), 0);
}

/// Every kind of counter counts, also on a creature that survives.
#[test]
fn parting_thoughts_draws_for_every_counter() {
    for (creature, dies) in [(&GRIZZLY_BEARS, true), (&DARKSTEEL_MYR, false)] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[PARTING_THOUGHTS])
            .unknown_library(P0, 5)
            .battlefield(P1, std::slice::from_ref(creature))
            .counters(P1, creature, CounterKind::PlusOnePlusOne, 2)
            .counters(P1, creature, CounterKind::Named("charge".into()), 1)
            .build();
        let target = Target::Object(bf(&s, P1, creature));
        let s = play(&s, P0, &PARTING_THOUGHTS, vec![target]);
        assert_eq!(s.find_on_battlefield(P1, creature).is_none(), dies);
        assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (3, 17));
    }
}

/// Each player plays the other's next turn, then it's over.
#[test]
fn cruel_entertainment_swaps_the_players_turns() {
    for first in [P0, P1] {
        let second = if first == P0 { P1 } else { P0 };
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[CRUEL_ENTERTAINMENT])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let twice = vec![Target::Player(first), Target::Player(first)];
        let refused = try_cast(&s, P0, &CRUEL_ENTERTAINMENT, twice, Payment::from_pool());
        assert!(refused.is_err());
        let targets = vec![Target::Player(first), Target::Player(second)];
        let s = play(&s, P0, &CRUEL_ENTERTAINMENT, targets);
        assert_eq!((s.decides_for(P0), s.decides_for(P1)), (P0, P1));
        let at = |s: &GameState, turn: u32| {
            advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
        };
        let s = at(&s, 2);
        assert_eq!((s.decides_for(P0), s.decides_for(P1)), (P0, P0));
        let s = at(&s, 3);
        assert_eq!((s.decides_for(P0), s.decides_for(P1)), (P1, P1));
        let s = at(&s, 4);
        assert_eq!((s.decides_for(P0), s.decides_for(P1)), (P0, P1));
    }
}
