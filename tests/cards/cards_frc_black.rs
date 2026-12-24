//! Behaviour tests for the black Reality Fracture Commander (FRC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Player `p` casts `card` from hand and the stack resolves.
fn play_out(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, p, card, targets, Payment::from_pool()))
}

/// Avacyn, Angel of Horror: "Whenever Avacyn or another nontoken creature
/// you control dies, return that card to the battlefield under your control
/// at the beginning of the next end step"; its ruling: dying together, each
/// comes back.
#[test]
fn avacyn_brings_back_everyone_who_died_with_her() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAISE_THE_ALARM, WRATH_OF_GOD])
        .battlefield(P0, &[AVACYN_ANGEL_OF_HORROR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play_out(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "Avacyn and the Bears, not the tokens");
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &AVACYN_ANGEL_OF_HORROR).is_some());
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::End);
    assert!(s.find_on_battlefield(P0, &AVACYN_ANGEL_OF_HORROR).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.permanents().count(), 2);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Avacyn: a creature you control but don't own comes back under your
/// control.
#[test]
fn avacyn_keeps_a_stolen_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ACT_OF_TREASON, MURDER])
        .battlefield(P0, &[AVACYN_ANGEL_OF_HORROR])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = play_out(&s, P0, &ACT_OF_TREASON, vec![giant]);
    let s = play_out(&s, P0, &MURDER, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Jhoira, Weatherlight Corsair: "Whenever Jhoira enters or attacks, target
/// opponent reveals cards from the top of their library until they reveal a
/// historic permanent card. You put that card onto the battlefield under
/// your control and lose life equal to that permanent's mana value. That
/// player puts the rest of the revealed cards on the bottom of their
/// library in a random order."
#[test]
fn jhoira_plunders_the_first_historic_permanent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[JHOIRA_WEATHERLIGHT_CORSAIR])
        .library(
            P1,
            &[
                // Historic, but not a permanent card.
                URZAS_RUINOUS_BLAST,
                GRIZZLY_BEARS,
                PLATINUM_EMPERION,
                HILL_GIANT,
            ],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JHOIRA_WEATHERLIGHT_CORSAIR,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let taken = bf(&s, P0, &PLATINUM_EMPERION);
    assert_eq!(s.object(taken).unwrap().owner, P1);
    // Its own ability is already working: that life can't be lost.
    assert_eq!(s.player(P0).life, 20);
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(library[0], find_in_library(&s, P1, &HILL_GIANT).unwrap());
}

/// Jhoira attacking; and an opponent with no historic permanent card.
#[test]
fn jhoira_pays_life_for_what_she_takes() {
    let attacks = |library: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[JHOIRA_WEATHERLIGHT_CORSAIR])
            .library(P1, library)
            .build();
        let jhoira = bf(&s, P0, &JHOIRA_WEATHERLIGHT_CORSAIR);
        let s = attack(&s, P0, &[jhoira], P1);
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        resolve_top(&s)
    };
    let s = attacks(&[HILL_GIANT, DARKSTEEL_MYR]);
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_MYR).is_some());
    assert_eq!(s.player(P0).life, 17);
    let s = attacks(&[HILL_GIANT, GRIZZLY_BEARS]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.permanents().count(), 1);
}
