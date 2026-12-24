//! Behaviour tests for the red cards of Commander 2016 (C16): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The ability works from the graveyard and refills both players.
#[test]
fn runehorn_hellkite_is_a_wheel_from_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[RUNEHORN_HELLKITE])
        .hand(P0, &[SHOCK, FOREST])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &RUNEHORN_HELLKITE,
        "Each player discards",
        Payment::from_pool(),
    );
    exiled(&s, &RUNEHORN_HELLKITE);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (7, 7));
}

fn cinderhorn() -> GameState {
    plenty(Scenario::new(), P0)
        .turn(2)
        .battlefield(P0, &[CHARGING_CINDERHORN])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build()
}

fn end_trigger(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player && s.turn.step == Step::End && !s.stack.is_empty()
    })
}

/// Each player's end step, yours too: a counter, then damage for them all,
/// to that player.
#[test]
fn charging_cinderhorn_burns_whoever_didnt_attack() {
    let s = resolve_top(&end_trigger(&cinderhorn(), P0));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 20));
    let s = resolve_top(&end_trigger(&s, P1));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
}

/// Ruling: gone in response, it deals damage for the counters it had.
#[test]
fn charging_cinderhorn_deals_its_last_counters() {
    let s = resolve_top(&end_trigger(&cinderhorn(), P0));
    let s = end_trigger(&s, P1);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let bull = Target::Object(bf(&s, P0, &CHARGING_CINDERHORN));
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![bull]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

#[test]
fn charging_cinderhorn_is_calm_after_an_attack() {
    let s = cinderhorn();
    let s = hit_unblocked(&s, bf(&s, P0, &CHARGING_CINDERHORN));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// Only an opponent's end step, and the token they get sends everything they
/// control into the next attack.
#[test]
fn goblin_spymaster_forces_the_opponent_to_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_SPYMASTER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "your own end step");
    let s = resolve_top(&end_trigger(&s, P1));
    let creatures = s.creatures_controlled_by(P1);
    assert_eq!(creatures.len(), 2);
    let goblin = *creatures
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(pt(&s, goblin), (1, 1));
    // P0's own creatures are free to stay home.
    let s = advance_until(&s, |s| s.turn.number == 4 && s.pending.is_some());
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[goblin], P0).is_err());
    assert!(try_declare_attack(&s, P1, &creatures, P0).is_ok());
}

/// Yours for the turn, untapped and ready, as it enters and in each of your
/// upkeeps.
#[test]
fn frenzied_fugue_borrows_the_permanent_each_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FRENZIED_FUGUE])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let mine = |s: &GameState| {
        let o = s.object(giant).unwrap();
        (o.controller, o.tapped, s.has_keyword(giant, Keyword::Haste))
    };
    let s = resolve_stack(&play(&s, P0, &FRENZIED_FUGUE, vec![Target::Object(giant)]));
    assert_eq!(mine(&s), (P0, false, true));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(mine(&s), (P1, false, false));
    let s = to_upkeep_trigger(&s);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(mine(&resolve_top(&s)), (P0, false, true));
}

/// Gone before its trigger resolves, it still borrows what it enchanted
/// (rule 608.2h).
#[test]
fn frenzied_fugue_destroyed_in_response() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[FRENZIED_FUGUE])
        .hand(P1, &[DISENCHANT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &FRENZIED_FUGUE, vec![Target::Object(giant)]);
    let fugue = Target::Object(bf(&s, P0, &FRENZIED_FUGUE));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&play(&s, P1, &DISENCHANT, vec![fugue]));
    assert!(s.find_on_battlefield(P0, &FRENZIED_FUGUE).is_none());
    bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
}

/// Each creature's own controller replaces it, whoever cast the spell; twice
/// if both were theirs.
#[test]
fn divergent_transformations_replaces_two_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DIVERGENT_TRANSFORMATIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .library(P0, &[SHOCK, SERRA_ANGEL, FOREST])
        .library(P1, &[FOREST, WIND_DRAKE, ORNITHOPTER])
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let cub = Target::Object(bf(&s, P1, &BEAR_CUB));
    let one = play(&s, P0, &DIVERGENT_TRANSFORMATIONS, vec![giant, bears]);
    exiled(&one, &HILL_GIANT);
    exiled(&one, &GRIZZLY_BEARS);
    bf(&one, P0, &SERRA_ANGEL);
    bf(&one, P1, &WIND_DRAKE);
    assert_eq!(one.player(P0).library.len(), 2);
    assert_eq!(one.player(P1).library.len(), 2);
    let two = play(&s, P0, &DIVERGENT_TRANSFORMATIONS, vec![giant, cub]);
    bf(&two, P1, &WIND_DRAKE);
    bf(&two, P1, &ORNITHOPTER);
    assert_eq!(two.player(P0).library.len(), 3);
    assert_eq!(two.player(P1).library.len(), 1);
}

/// One target gone: only the other is exiled and replaced; {5}{R} for two
/// players.
#[test]
fn divergent_transformations_with_a_target_gone() {
    let s = plenty(Scenario::new(), P1)
        .hand(P0, &[DIVERGENT_TRANSFORMATIONS])
        .hand(P1, &[MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let alone = try_cast(
        &s,
        P0,
        &DIVERGENT_TRANSFORMATIONS,
        vec![giant],
        Payment::from_pool(),
    );
    assert!(alone.is_err());
    let s = cast(
        &s,
        P0,
        &DIVERGENT_TRANSFORMATIONS,
        vec![giant, bears],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&play(&s, P1, &MURDER, vec![bears]));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    // No creature card in the library: nothing enters.
    assert_eq!(s.permanents().count(), 0);
    assert_eq!(s.player(P1).library.len(), 2);
}
