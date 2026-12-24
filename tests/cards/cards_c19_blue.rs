//! Behaviour tests for the blue Commander 2019 (C19) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Kadena's Silencer: turned face up, it counters every ability opponents
/// control, not their spells and not your abilities; megamorph gives it a
/// +1/+1 counter.
#[test]
fn kadenas_silencer_counters_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .hand(P0, &[KADENAS_SILENCER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (s, silencer) = play_face_down(&s, P0, &KADENAS_SILENCER);
    let s = use_ability(
        &s,
        P0,
        &PRODIGAL_SORCERER,
        "damage",
        vec![Target::Player(P1)],
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = use_ability(
        &s,
        P1,
        &PRODIGAL_SORCERER,
        "damage",
        vec![Target::Player(P0)],
    )
    .unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = turn_face_up(&s, P0, silencer, 0);
    assert_eq!(pt(&s, silencer), (3, 2));
    assert_eq!(s.stack.len(), 4);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 19));
}

/// Mass Diminish: the creatures the player controls then are 1/1 until your
/// next turn, whatever counters and later effects add; later arrivals
/// aren't. It has flashback.
#[test]
fn mass_diminish_shrinks_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[MASS_DIMINISH])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_graveyard(P0, &MASS_DIMINISH).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], flashback).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    let s = Scenario::new().battlefield(P1, &[SERRA_ANGEL]).add_to(&s);
    let sizes = |s: &GameState| {
        (
            pt(s, bf(s, P1, &GRIZZLY_BEARS)),
            pt(s, bf(s, P1, &HILL_GIANT)),
            pt(s, bf(s, P1, &SERRA_ANGEL)),
            pt(s, bf(s, P0, &HILL_GIANT)),
        )
    };
    let small = ((1, 1), (2, 2), (4, 4), (3, 3));
    assert_eq!(sizes(&s), small);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(sizes(&s), small);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(sizes(&s), ((2, 2), (4, 4), (4, 4), (3, 3)));
}

/// P0 has Sudden Substitution and the Bears, P1 the Giant and a Shock on P0
/// on the stack; P0 to act.
fn shocked() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, PRODIGAL_SORCERER])
        .hand(P0, &[SUDDEN_SUBSTITUTION, SHOCK])
        .hand(P1, &[SHOCK, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = s.stack[0].source_object();
    (act(&s, GameAction::pass(P1)), shock)
}

/// Sudden Substitution: the spell and the creature change hands, and the
/// spell's controller, now you, may choose new targets for it. Nobody can
/// respond with an ability that isn't a mana ability (split second).
#[test]
fn sudden_substitution_trades_a_creature_for_a_spell() {
    let (s, shock) = shocked();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SUDDEN_SUBSTITUTION,
        vec![Target::Object(shock), Target::Object(bears)],
        Payment::from_pool(),
    );
    let passed = act(&s, GameAction::pass(P0));
    let ping = vec![Target::Player(P0)];
    assert!(use_ability(&passed, P1, &PRODIGAL_SORCERER, "damage", ping).is_err());
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack[0].controller, P0);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.object(bears).unwrap().controller, P1, "indefinitely");
}

/// Sudden Substitution's rulings: with both under one player's control
/// nothing is exchanged, but the spell's controller may still choose new
/// targets for it. A creature spell isn't a target.
#[test]
fn sudden_substitution_without_an_exchange() {
    let (s, shock) = shocked();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_SUBSTITUTION,
        vec![Target::Object(shock), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().controller, P1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P1, vec![Target::Object(bears)]);
    assert_eq!(s.stack[0].controller, P1);
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none());
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SUDDEN_SUBSTITUTION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let targets = vec![
        Target::Object(s.stack[0].source_object()),
        Target::Object(bf(&s, P1, &HILL_GIANT)),
    ];
    assert!(try_cast(&s, P0, &SUDDEN_SUBSTITUTION, targets, Payment::from_pool()).is_err());
}

/// Thought Sponge: a counter for each card the opponent drew this turn; it
/// draws its last power in cards as it dies.
#[test]
fn thought_sponge_soaks_up_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .hand(P0, &[THOUGHT_SPONGE])
        .hand(P1, &[DIVINATION, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 3)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P1, &DIVINATION, vec![]);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &THOUGHT_SPONGE, vec![]);
    let sponge = bf(&s, P0, &THOUGHT_SPONGE);
    assert_eq!(pt(&s, sponge), (3, 3));
    let s = Scenario::new().mana(P1, ManaType::Red, 2).add_to(&s);
    let hand = s.player(P0).hand.len();
    let s = play(&s, P1, &SHOCK, vec![Target::Object(sponge)]);
    let s = settle(&play(&s, P1, &SHOCK, vec![Target::Object(sponge)]));
    assert!(s.object(sponge).is_none());
    assert_eq!(s.player(P0).hand.len(), hand + 3);
}

/// Thought Sponge with nothing drawn by the opponent this turn, whatever you
/// drew yourself.
#[test]
fn thought_sponge_ignores_your_draws() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_SPONGE, DIVINATION])
        .mana(P0, ManaType::Blue, 7)
        .unknown_library(P0, 9)
        .build();
    let s = play(
        &play(&s, P0, &DIVINATION, vec![]),
        P0,
        &THOUGHT_SPONGE,
        vec![],
    );
    assert_eq!(pt(&s, bf(&s, P0, &THOUGHT_SPONGE)), (1, 1));
}

/// P0 casts Wall of Stolen Identity as a copy of P1's Hill Giant, its "when
/// you do" on the stack.
fn stolen() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[WALL_OF_STOLEN_IDENTITY])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(
        &play(&s, P0, &WALL_OF_STOLEN_IDENTITY, vec![]),
        P0,
        vec![giant],
    );
    let wall = bf(&s, P0, &HILL_GIANT);
    (s, giant, wall)
}

/// Wall of Stolen Identity: a copy that's also a Wall with defender; the
/// copied creature is tapped and stays tapped while you control the Wall.
#[test]
fn wall_of_stolen_identity_ties_up_the_original() {
    let (s, giant, wall) = stolen();
    let chars = s.characteristics(wall).unwrap();
    assert!(chars.has_subtype("Wall") && chars.has_subtype("Giant"));
    assert_eq!(pt(&s, wall), (3, 3));
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert!(!s.object(giant).unwrap().tapped, "it can be answered first");
    let s = resolve_top(&s);
    assert!(s.object(giant).unwrap().tapped && !s.object(wall).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(giant).unwrap().tapped);
    // The Wall gone, it untaps as usual.
    let s = act(&s, GameAction::pass(P1));
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(wall)]);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!s.object(giant).unwrap().tapped);
}

/// Wall of Stolen Identity's ruling: gone before its trigger resolves, the
/// creature is tapped but untaps as normal. Without a copy it's a 0/0.
#[test]
fn wall_of_stolen_identity_gone_early_or_copying_nothing() {
    let (s, giant, wall) = stolen();
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(wall)]);
    let s = resolve_top(&s);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.object(giant).unwrap().tapped);

    let s = Scenario::new()
        .hand(P0, &[WALL_OF_STOLEN_IDENTITY])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = choose(&play(&s, P0, &WALL_OF_STOLEN_IDENTITY, vec![]), P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &WALL_OF_STOLEN_IDENTITY).is_some());
    assert!(!s.object(bf(&s, P1, &HILL_GIANT)).unwrap().tapped);
}

/// Leadership Vacuum: a player with no commander returns nothing, and you
/// draw a card anyway (its ruling).
#[test]
fn leadership_vacuum_draws_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LEADERSHIP_VACUUM])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let creature = vec![Target::Object(bears)];
    assert!(try_cast(&s, P0, &LEADERSHIP_VACUUM, creature, Payment::from_pool()).is_err());
    let s = play(&s, P0, &LEADERSHIP_VACUUM, vec![Target::Player(P1)]);
    assert!(s.object(bears).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}
