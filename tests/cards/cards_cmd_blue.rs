//! Behaviour tests for the blue Commander 2011 (CMD) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Riddlekeeper: two cards for each creature attacking you or your
/// planeswalker, from its controller's library.
#[test]
fn riddlekeeper_mills_the_attackers_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RIDDLEKEEPER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = attack(&s, P1, &attackers, P0);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).library.len(), 6);
    assert_eq!(s.player(P0).library.len(), 10);
}

/// Riddlekeeper doesn't care about your own attackers.
#[test]
fn riddlekeeper_ignores_your_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RIDDLEKEEPER])
        .build();
    let keeper = bf(&s, P0, &RIDDLEKEEPER);
    assert!(attack(&s, P0, &[keeper], P1).stack.is_empty());
}

fn trench_gorger(library: &[OracleId]) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRENCH_GORGER, UNSUMMON])
        .library(P0, library)
        .build();
    play(&s, P0, &TRENCH_GORGER, vec![])
}

/// Trench Gorger: as big as the number of lands exiled, for good, whatever
/// becomes of them.
#[test]
fn trench_gorger_is_as_big_as_the_lands_it_exiles() {
    let s = resolve_top(&trench_gorger(&[ISLAND, ISLAND, FOREST, GRIZZLY_BEARS]));
    let gorger = bf(&s, P0, &TRENCH_GORGER);
    assert_eq!(pt(&s, gorger), (6, 6));
    let declined = option(&s, P0, 0);
    assert_eq!(pt(&declined, gorger), (6, 6));
    assert_eq!(declined.player(P0).library.len(), 4);

    let s = option(&s, P0, 1);
    let islands: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&ISLAND))
        .collect();
    let two = choose(&s, P0, islands);
    assert_eq!(pt(&two, gorger), (2, 2));
    assert_eq!(two.player(P0).library.len(), 2);
    let next_turn = advance_until(&two.clone(), |s| s.turn.step == Step::End);
    assert_eq!(pt(&next_turn, gorger), (2, 2));
    // "Any number" may be none: then it's 0/0.
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_graveyard(P0, &TRENCH_GORGER).is_some());
}

/// Trench Gorger's ruling: gone before its ability resolves, you may still
/// search.
#[test]
fn trench_gorger_searches_even_when_its_gone() {
    let s = trench_gorger(&[ISLAND, GRIZZLY_BEARS]);
    let gorger = bf(&s, P0, &TRENCH_GORGER);
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(gorger)]);
    let s = option(&resolve_top(&s), P0, 1);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(exiled_owned_by(&s, P0).len() == 1);
    assert!(s.find_in_hand(P0, &TRENCH_GORGER).is_some());
}

/// Trench Gorger under Stranglehold: you can't choose to search (its
/// ruling), so it stays 6/6 and nothing is shuffled.
#[test]
fn trench_gorger_cant_search_under_stranglehold() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRENCH_GORGER])
        .battlefield(P1, &[STRANGLEHOLD])
        .library(P0, &[ISLAND, GRIZZLY_BEARS])
        .build();
    let s = resolve_stack(&play(&s, P0, &TRENCH_GORGER, vec![]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(pt(&s, bf(&s, P0, &TRENCH_GORGER)), (6, 6));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Vow of Flight: +2/+2, flying, and no attack on the Aura's controller.
#[test]
fn vow_of_flight_gives_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &VOW_OF_FLIGHT, P1, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

/// Spell Crumple: both cards end up on the bottom of their owners' libraries.
#[test]
fn spell_crumple_buries_both_spells() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P0, &[SPELL_CRUMPLE])
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SPELL_CRUMPLE, vec![Target::Object(bears)]);
    let bottom = |p: PlayerId| {
        let id = *s.player(p).library.last().unwrap();
        s.object(id).unwrap().card.oracle_id.clone().unwrap()
    };
    assert_eq!(bottom(P0), SPELL_CRUMPLE);
    assert_eq!(bottom(P1), GRIZZLY_BEARS);
    assert!(s.stack.is_empty());
}

/// Spell Crumple's rulings: a spell that can't be countered resolves, and
/// Spell Crumple still goes to the bottom; with its target gone, it does
/// nothing and goes to the graveyard.
#[test]
fn spell_crumple_against_what_it_cant_counter() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P0, &[SPELL_CRUMPLE, COUNTERSPELL])
        .hand(P1, &[SUPREME_VERDICT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let cast_first = |card: &OracleId| {
        let s = act(
            &cast(&s, P1, card, vec![], Payment::from_pool()),
            GameAction::pass(P1),
        );
        let spell = spell_at(&s, 0);
        (
            cast(
                &s,
                P0,
                &SPELL_CRUMPLE,
                vec![Target::Object(spell)],
                Payment::from_pool(),
            ),
            spell,
        )
    };
    let (verdict, _) = cast_first(&SUPREME_VERDICT);
    let verdict = resolve_top(&verdict);
    assert_eq!(verdict.stack.len(), 1);
    assert_eq!(verdict.player(P0).library.len(), 4);

    let (s, bears) = cast_first(&GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &SPELL_CRUMPLE).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Minds Aglow: the total paid is what each player draws; nobody has to pay.
#[test]
fn minds_aglow_draws_the_total_for_each_player() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[MINDS_AGLOW])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = play(&s, P0, &MINDS_AGLOW, vec![]);
    let hands = |s: &GameState| [P0, P1].map(|p| s.player(p).hand.len());
    let paid = pay(&s, P0, Some(Payment::from_pool().times(3)));
    let paid = pay(&paid, P1, Some(Payment::from_pool().times(2)));
    assert_eq!(hands(&paid), [5, 5]);
    let only_them = pay(&pay(&s, P0, None), P1, Some(Payment::from_pool().times(2)));
    assert_eq!(hands(&only_them), [2, 2]);
    let nobody = pay(&pay(&s, P0, None), P1, None);
    assert_eq!(hands(&nobody), [0, 0]);
}
