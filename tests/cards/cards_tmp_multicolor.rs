//! Behaviour tests for the multicolored Tempest (TMP) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn cards_08_lobotomy(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[LOBOTOMY])
        .hand(P1, hand)
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS]);
    let s = pool_for(s, P0, "{2}{U}{B}").build();
    resolve_top(&cast(
        &s,
        P0,
        &LOBOTOMY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ))
}

/// The chosen card and every card with its name leave the hand, graveyard
/// and library (the battlefield is untouched); a basic land can't be chosen.
/// The chosen card is exiled even when nothing else is found.
#[test]
fn lobotomy_exiles_the_chosen_card_and_the_copies_found() {
    let s = cards_08_lobotomy(&[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST]);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    // Finding copies in the hand and library is optional.
    let found = choose(&s, P0, vec![]);
    assert_eq!(exiled_owned_by(&found, P1).len(), 2, "graveyard and chosen");
    assert_eq!(found.player(P1).hand.len(), 2);
    assert_eq!(found.player(P1).library.len(), 3);
    assert!(found.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());

    let mut all: Vec<ObjectId> = s.player(P1).hand.clone();
    all.extend(s.player(P1).library.clone());
    all.retain(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS));
    assert_eq!(all.len(), 3);
    let s = choose(&s, P0, all);
    assert_eq!(exiled_owned_by(&s, P1).len(), 4);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Ruling: with no card to choose you still search, but exile nothing.
#[test]
fn lobotomy_against_an_empty_hand_exiles_nothing() {
    let s = cards_08_lobotomy(&[]);
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![]),
        None => s,
    };
    assert!(exiled_owned_by(&s, P1).is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Dracoplasm: its power and toughness become the totals of the creatures
/// sacrificed, as they were (a pumped one counts so); then firebreathing.
#[test]
fn dracoplasm_becomes_the_total_of_the_creatures_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[DRACOPLASM])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let payment = Payment::from_pool().with_pool(vec![0, 2]);
    let s = resolve_top(&cast(&s, P0, &DRACOPLASM, vec![], payment));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    let s = choose(&s, P0, candidates);
    let id = s.find_on_battlefield(P0, &DRACOPLASM).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(6)));
    assert!(s.has_keyword(id, Keyword::Flying));
    let i = ability_index(&s, id, "+1/+0");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(7), Some(6)));
}

/// Soltari Guerrillas: its next combat damage to an opponent goes to the
/// target creature instead.
#[test]
fn soltari_guerrillas_redirects_its_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOLTARI_GUERRILLAS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let it = s.find_on_battlefield(P0, &SOLTARI_GUERRILLAS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[it], P1);
    let i = ability_index(&s, it, "The next time");
    let on = vec![Target::Object(giant)];
    let s = resolve_top(&activate(&s, P0, it, i, on, Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Wood Sage: every card of the four with the name goes to hand, the rest to
/// the graveyard.
#[test]
fn wood_sage_takes_all_cards_with_the_name() {
    let s = Scenario::new()
        .battlefield(P0, &[WOOD_SAGE])
        .library(P0, &[HILL_GIANT, FOREST, HILL_GIANT, SHOCK, HILL_GIANT])
        .build();
    let sage = s.battlefield[0];
    let s = resolve_top(&activate(&s, P0, sage, 0, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Hill Giant");
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}
