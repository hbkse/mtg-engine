//! Behaviour tests for the colorless Secrets of Strixhaven Commander (SOC)
//! cards: each test plays the card and checks the result against its oracle
//! text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Taps the Infiniscope for its mana.
fn tap(s: &GameState) -> GameState {
    let scope = bf(s, P0, &BRASS_INFINISCOPE);
    activate(s, P0, scope, 0, vec![], Payment::default()).unwrap()
}

#[test]
fn brass_infiniscope() {
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_INFINISCOPE])
        .hand(P0, &[BLAZE, BLAZE, SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 9)
        .build();
    let blaze = |s: &GameState, x| {
        cast_x(
            s,
            P0,
            &BLAZE,
            vec![Target::Player(P1)],
            x,
            Payment::from_pool(),
        )
    };
    // A mana ability: no stack, two colorless mana.
    let s = tap(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    // A spell without {X} doesn't trigger it, and it still waits.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // X = 5: a card and 2 life, before the spell resolves.
    let s = blaze(&s, 5);
    assert_eq!(s.stack.len(), 2);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    // "Next": the second one doesn't.
    let s = blaze(&s, 1);
    assert_eq!(s.stack.len(), 1);

    // X = 1: a card and no life.
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_INFINISCOPE])
        .hand(P0, &[BLAZE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = resolve_stack(&blaze(&tap(&s), 1));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn brass_infiniscope_tapped_for_the_x_spell_itself() {
    // Rule 601.2g: the mana ability resolves before the spell becomes cast
    // (601.2i), so casting it triggers.
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_INFINISCOPE, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .unknown_library(P0, 5)
        .build();
    let sources = [bf(&s, P0, &MOUNTAIN), bf(&s, P0, &BRASS_INFINISCOPE)];
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        2,
        Payment::tap(&sources),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn brass_infiniscope_with_the_spell_countered_or_the_turn_over() {
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_INFINISCOPE])
        .hand(P0, &[BLAZE])
        .hand(P1, &[COUNTERSPELL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast_x(
        &tap(&s),
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        6,
        Payment::from_pool(),
    );
    let blaze = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(blaze)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20, "countered");
    assert_eq!(s.player(P0).life, 23, "half of 6");
    assert_eq!(s.player(P0).hand.len(), 1);

    // "This turn" only.
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_INFINISCOPE, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&tap(&s), |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        0,
        Payment::tap(&[bf(&s, P0, &MOUNTAIN)]),
    );
    assert_eq!(s.stack.len(), 1);
}
