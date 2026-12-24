//! Behaviour tests for the black Edge of Eternities Commander (EOC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn attack_with_wastewaker(scenario: Scenario) -> GameState {
    let s = scenario
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EUMIDIAN_WASTEWAKER])
        .unknown_library(P0, 5)
        .build();
    let me = bf(&s, P0, &EUMIDIAN_WASTEWAKER);
    resolve_top(&attack(&s, P0, &[me], P1))
}

/// Eumidian Wastewaker: you choose first, then defending player, and only
/// then does anything move; a card for each land card, discarded or
/// sacrificed.
#[test]
fn eumidian_wastewaker_draws_for_each_land_card() {
    let s = attack_with_wastewaker(
        Scenario::new()
            .hand(P0, &[FOREST])
            .hand(P1, &[SHOCK])
            .battlefield(P1, &[ISLAND, HILL_GIANT]),
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one or the other, not neither"
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "not yet");
    let island = bf(&s, P1, &ISLAND);
    let both = choose(&s, P1, vec![island]);
    assert!(both.find_in_graveyard(P0, &FOREST).is_some());
    assert!(both.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(both.player(P0).hand.len(), 2);
    assert_eq!(both.player(P1).hand.len(), 1);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let one = choose(&s, P1, vec![shock]);
    assert!(one.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(one.player(P0).hand.len(), 1);
}

/// Eumidian Wastewaker: with no card in hand a player sacrifices a
/// permanent, itself if that's all; a player with neither does nothing. A
/// land that's no land card (Ashaya's creatures, a land token) draws none.
#[test]
fn eumidian_wastewaker_sacrifices_without_a_hand() {
    let s = attack_with_wastewaker(Scenario::new());
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &EUMIDIAN_WASTEWAKER).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);

    let s = attack_with_wastewaker(
        Scenario::new()
            .battlefield(P0, &[ASHAYA_SOUL_OF_THE_WILD])
            .battlefield(P1, &[HILL_GIANT]),
    );
    let ashaya = bf(&s, P0, &ASHAYA_SOUL_OF_THE_WILD);
    let s = choose(&s, P0, vec![ashaya]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);

    let mut token = registry::card(&FOREST).unwrap();
    token.is_token = true;
    let s = attack_with_wastewaker(Scenario::new().permanent(P1, token));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert!(s.permanents_controlled_by(P1).is_empty());
}

/// Eumidian Wastewaker: what can't be sacrificed isn't offered, and a
/// player whom opponents can't make discard or sacrifice does neither.
#[test]
fn eumidian_wastewaker_against_protection() {
    let s =
        attack_with_wastewaker(Scenario::new().battlefield(P1, &[SIGARDA_HOST_OF_HERONS, ISLAND]));
    assert!(s.pending.is_some());
    let island = bf(&s, P1, &ISLAND);
    let s = choose(&s, P1, vec![island]);
    assert!(s.object(island).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Eumidian Wastewaker's encore token attacks and triggers in its turn.
#[test]
fn eumidian_wastewaker_encores() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[EUMIDIAN_WASTEWAKER])
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND])
        .unknown_library(P0, 3)
        .build();
    let s = activate_from_graveyard(&s, P0, &EUMIDIAN_WASTEWAKER, "Encore", Payment::from_pool());
    let token = bf(&s, P0, &EUMIDIAN_WASTEWAKER);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[token], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(s.player(P0).hand.len(), 2);
}
