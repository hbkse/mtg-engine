//! "Partner with [name]" (rule 702.124j): the deck-building ability, which
//! does nothing here, and the enters trigger that lets target player search
//! their own library for the named card.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Handler" {G} 1/1, partner with Bear Cub.
fn handler() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-handler"),
        "Test Handler",
        "{G}",
        &["Human"],
        1,
        1,
    )
    .partner_with("Bear Cub")
}

/// The handler entered and its trigger resolving, targeting `target`: the
/// question whether to search.
fn resolving(target: PlayerId) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, handler())
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[FOREST, BEAR_CUB])
        .library(P1, &[FOREST, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Handler").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(target)]);
    resolve_top(&s)
}

fn shuffled(s: &GameState, player: PlayerId) -> bool {
    s.history
        .this_turn
        .iter()
        .any(|e| matches!(e, GameEvent::Shuffled { player: p, .. } if *p == player))
}

fn asked(s: &GameState) -> Option<PlayerId> {
    s.pending.as_ref().map(|d| d.player())
}

/// The controller finds the named card, and only that one, in their own
/// library.
#[test]
fn rule_702_124j_controller_finds_the_named_card() {
    let s = resolving(P0);
    assert_eq!(asked(&s), Some(P0));
    let s = option(&s, P0, 1);
    let lib = s.player(P0).library.clone();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![lib[0]],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "a Forest");
    let s = choose(&s, P0, vec![lib[1]]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(shuffled(&s, P0));
    assert!(!shuffled(&s, P1));
}

/// Another player as the target decides whether to search, searches their
/// own library, reveals the card and puts it into their own hand.
#[test]
fn rule_702_124j_the_target_player_searches_their_own_library() {
    let s = resolving(P1);
    assert_eq!(asked(&s), Some(P1), "the target player decides");
    let s = option(&s, P1, 1);
    assert_eq!(asked(&s), Some(P1), "and chooses");
    let bear = find_in_library(&s, P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bear]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(log_names(&s, P0, "Bear Cub"), "revealed to the opponent");
    assert!(shuffled(&s, P1));
    assert!(!shuffled(&s, P0));
}

/// "May search": declined, nobody searches and nothing is shuffled.
#[test]
fn rule_702_124j_the_target_player_may_decline() {
    let s = option(&resolving(P1), P1, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    assert!(!shuffled(&s, P1));
}

/// Rules 701.23a-b: a player who searches may fail to find the card, and
/// shuffles all the same.
#[test]
fn rule_702_124j_the_search_may_find_nothing() {
    let s = option(&resolving(P1), P1, 1);
    let s = choose(&s, P1, vec![]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    assert!(shuffled(&s, P1));
}

/// Rule 702.124j: two abilities, the first of them the partner keyword.
#[test]
fn rule_702_124j_partner_with_is_two_abilities() {
    let card = handler();
    assert_eq!(card.abilities.len(), 2);
    assert_eq!(card.abilities[0], Ability::Keyword(Keyword::Partner));
    let Ability::Triggered(t) = &card.abilities[1] else {
        panic!("the enters trigger");
    };
    assert!(
        t.text
            .as_ref()
            .unwrap()
            .starts_with("Partner with Bear Cub (When this creature enters")
    );
}
