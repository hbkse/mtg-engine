//! Behaviour tests for the black Modern Horizons 3 Commander (M3C) cards: each
//! test puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Barrowgoyf ------------------------------------------------------------

/// Its power counts card types, not cards, in all graveyards; it works in
/// every zone.
#[test]
fn barrowgoyf_counts_the_card_types_in_all_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[BARROWGOYF])
        .hand(P0, &[BARROWGOYF])
        .graveyard(P0, &[ORNITHOPTER, ORNITHOPTER])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &BARROWGOYF)), (3, 4));
    let in_hand = s.find_in_hand(P0, &BARROWGOYF).unwrap();
    let c = s.characteristics(in_hand).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(4)));
}

/// P0's Barrowgoyf, a 2/3 with an instant and a land card in P1's graveyard,
/// has hit P1, its trigger on the stack; P0's library is `library`.
fn barrowgoyf_hits(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BARROWGOYF])
        .graveyard(P1, &[LIGHTNING_BOLT, FOREST])
        .library(P0, library)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &BARROWGOYF));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    s
}

/// "You may mill that many cards. If you do, you may put a creature card
/// from among them into your hand."
#[test]
fn barrowgoyf_mills_the_damage_and_takes_a_creature_card() {
    let s = resolve_top(&barrowgoyf_hits(&[GRIZZLY_BEARS, FOREST, HILL_GIANT]));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    assert!(declined.pending.is_none());

    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).library.len(), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Rule 701.17b: a player can't choose to mill more cards than their
/// library holds.
#[test]
fn barrowgoyf_doesnt_offer_to_mill_more_than_the_library_holds() {
    let s = resolve_top(&barrowgoyf_hits(&[GRIZZLY_BEARS]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Bismuth Mindrender ----------------------------------------------------

/// Bismuth Mindrender has hit P1, whose library this is, and its trigger
/// has resolved up to the offer to cast.
fn mindrender_hits(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BISMUTH_MINDRENDER])
        .library(P1, library)
        .build();
    let mindrender = bf(&s, P0, &BISMUTH_MINDRENDER);
    assert!(s.characteristics(mindrender).unwrap().colors.is_empty());
    assert!(s.has_keyword(mindrender, Keyword::Menace));
    resolve_top(&hit_unblocked(&s, mindrender))
}

fn offered() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::default()
    }
}

/// The damaged player exiles down to a nonland card, and P0 casts it for
/// life equal to its mana value; not for mana or for free.
#[test]
fn bismuth_mindrender_casts_the_exiled_card_for_life() {
    let s = mindrender_hits(&[FOREST, HILL_GIANT, ISLAND]);
    assert_eq!(s.player(P1).life, 16);
    exiled(&s, &FOREST);
    assert_eq!(s.player(P1).library.len(), 1);
    let giant = exiled(&s, &HILL_GIANT);
    assert!(cast_from(&s, P0, giant, vec![], free()).is_err());
    assert!(cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err());
    let cast = cast_from(&s, P0, giant, vec![], offered()).unwrap();
    assert_eq!(cast.player(P0).life, 16);
    let cast = resolve_top(&cast);
    bf(&cast, P0, &HILL_GIANT);

    let declined = option(&s, P0, 0);
    exiled(&declined, &HILL_GIANT);
    assert_eq!(declined.player(P0).life, 20);
}

/// The ruling: X is 0 for a spell cast this way (Walking Ballista costs no
/// life).
#[test]
fn bismuth_mindrender_casts_an_x_spell_with_x_0() {
    let s = mindrender_hits(&[WALKING_BALLISTA]);
    let ballista = exiled(&s, &WALKING_BALLISTA);
    let with_x = GameAction::cast(P0, ballista)
        .x(3)
        .payment(offered())
        .build();
    assert!(apply(&s, with_x, &ApplyFlags::NONE).is_err());
    let s = cast_from(&s, P0, ballista, vec![], offered()).unwrap();
    assert_eq!(s.player(P0).life, 20);
}

/// "The spell's mana value": an Adventure cast this way costs the
/// Adventure's (Petty Theft, {1}{U}), not the creature card's 3.
#[test]
fn bismuth_mindrender_pays_the_mana_value_of_the_spell_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[BISMUTH_MINDRENDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[BRAZEN_BORROWER_PETTY_THEFT])
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &BISMUTH_MINDRENDER)));
    let borrower = exiled(&s, &BRAZEN_BORROWER_PETTY_THEFT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(
        &s,
        GameAction::cast(P0, borrower)
            .adventure(true)
            .targets(vec![Target::Object(bears)])
            .payment(offered())
            .build(),
    );
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Final Act -------------------------------------------------------------

/// P0 casts Final Act with these modes and it resolves; both players have
/// two poison counters and P1 also three energy.
fn final_act(modes: Vec<usize>) -> GameState {
    let mut s = Scenario::new()
        .hand(P0, &[FINAL_ACT])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(
            P1,
            &[
                HILL_GIANT,
                GARRUK_WILDSPEAKER,
                INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
            ],
        )
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 6)
        .build();
    for p in [P0, P1] {
        s.player_mut(p).set_counter(CounterKind::poison(), 2);
    }
    s.player_mut(P1).set_energy(3);
    let card = s.find_in_hand(P0, &FINAL_ACT).unwrap();
    resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
    ))
}

/// Each mode does only its own instruction.
#[test]
fn final_act_does_what_each_mode_says() {
    let battle = |s: &GameState| {
        s.find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
            .is_some()
    };
    let garruk = |s: &GameState| s.find_on_battlefield(P1, &GARRUK_WILDSPEAKER).is_some();
    let creatures = |s: &GameState| {
        [
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        ]
    };
    let s = final_act(vec![0]);
    assert_eq!(creatures(&s), [false, false]);
    assert!(garruk(&s) && battle(&s));
    let s = final_act(vec![1]);
    assert_eq!(creatures(&s), [true, true]);
    assert!(!garruk(&s) && battle(&s));
    let s = final_act(vec![2]);
    assert!(garruk(&s) && !battle(&s));
    let s = final_act(vec![3]);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    exiled(&s, &SHOCK);
    assert!(garruk(&s) && battle(&s));
    let s = final_act(vec![4]);
    assert_eq!(s.player(P1).energy(), 0);
    assert_eq!(s.player(P1).counter(&CounterKind::poison()), 0);
    assert_eq!(s.player(P0).counter(&CounterKind::poison()), 2);
}

/// The ruling: the chosen modes happen in the order written, so what was
/// destroyed is exiled from the graveyards.
#[test]
fn final_act_exiles_what_it_destroyed_with_every_mode() {
    let s = final_act(vec![0, 1, 2, 3, 4]);
    for card in [&HILL_GIANT, &GARRUK_WILDSPEAKER, &GRIZZLY_BEARS] {
        exiled(&s, card);
    }
    bf(&s, P0, &SOL_RING);
    assert_eq!(s.player(P1).energy(), 0);
}

// ----- Mutated Cultist -------------------------------------------------------

/// P0 casts Mutated Cultist with two Hill Giants in hand; the "when you cast
/// this spell" trigger asks for its target. P1's Grizzly Bears have three
/// counters of two kinds, and P1 two poison and one energy.
fn cast_mutated_cultist() -> GameState {
    let mut s = Scenario::new()
        .hand(P0, &[MUTATED_CULTIST, HILL_GIANT, HILL_GIANT])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P1).set_counter(CounterKind::poison(), 2);
    s.player_mut(P1).set_energy(1);
    let s = cast(&s, P0, &MUTATED_CULTIST, vec![], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    s
}

/// `s` with {R}{R} in P0's pool: a Hill Giant ({3}{R}) needs {3} less.
fn with_two_red(s: &GameState) -> GameState {
    Scenario::new().mana(P0, ManaType::Red, 2).add_to(s)
}

/// It removes every counter from a permanent; the next spell costs {1} less
/// for each, and only that one. The trigger resolves before the Cultist.
#[test]
fn mutated_cultist_takes_a_permanents_counters_for_a_cheaper_spell() {
    let s = cast_mutated_cultist();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (2, 2));
    assert!(s.object(bears).unwrap().counters.is_empty());
    assert_eq!(s.player(P1).energy(), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let cultist = bf(&s, P0, &MUTATED_CULTIST);
    assert!(s.has_keyword(cultist, Keyword::Deathtouch));
    assert!(s.characteristics(cultist).unwrap().colors.is_empty());
    let s = play(&with_two_red(&s), P0, &HILL_GIANT, vec![]);
    bf(&s, P0, &HILL_GIANT);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
}

/// Or every counter the opponent has.
#[test]
fn mutated_cultist_takes_an_opponents_counters() {
    let s = cast_mutated_cultist();
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).energy(), 0);
    assert_eq!(s.player(P1).counter(&CounterKind::poison()), 0);
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (4, 4));
    play(&with_two_red(&s), P0, &HILL_GIANT, vec![]);
}

/// The rulings: it may target a permanent with no counters, but not you;
/// "up to one": nothing. Either way nothing costs less.
#[test]
fn mutated_cultist_may_target_nothing_but_never_you() {
    let s = cast_mutated_cultist();
    let you = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(P0)],
    };
    assert!(apply(&s, you, &ApplyFlags::NONE).is_err());
    let ring = Target::Object(bf(&s, P0, &SOL_RING));
    for target in [Target::Unchosen, ring] {
        let s = resolve_stack(&choose_targets(&s, P0, vec![target]));
        let s = with_two_red(&s);
        assert_eq!(s.player(P1).energy(), 1);
        assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    }
}

/// Rule 701.17c: a card milled into exile (Rest in Peace) is still one of the
/// cards milled this way.
#[test]
fn barrowgoyf_finds_a_creature_card_milled_into_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[BARROWGOYF, REST_IN_PEACE])
        .counters(P0, &BARROWGOYF, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK])
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &BARROWGOYF)));
    let s = option(&s, P0, 1);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}
