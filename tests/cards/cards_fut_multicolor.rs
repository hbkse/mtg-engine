//! Behaviour tests for the multicolored Future Sight (FUT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Glittering Wish: puts a multicolored card from outside the game into
/// your hand (a monocolored one isn't offered); the Wish is exiled.
#[test]
fn glittering_wish_fetches_only_a_multicolored_sideboard_card() {
    let s = Scenario::new()
        .hand(P0, &[GLITTERING_WISH])
        .sideboard(P0, &[GRIZZLY_BEARS, GOLGARI_CHARM])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLITTERING_WISH,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GOLGARI_CHARM).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).sideboard.len(), 1);
    // Exiled, not in the graveyard.
    assert!(s.find_in_graveyard(P0, &GLITTERING_WISH).is_none());
    assert!(!exiled_owned_by(&s, P0).is_empty());
}

/// Jhoira of the Ghitu: {2}, exile a nonland card from hand: four time
/// counters on it and it gains suspend; four upkeeps later it is cast free
/// and (a creature) has haste. A land can't be exiled; a card with suspend
/// of its own still gets four counters, not its own number.
#[test]
fn jhoira_suspends_a_card_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[JHOIRA_OF_THE_GHITU])
        .hand(P0, &[GRIZZLY_BEARS, FOREST, PETRIFIED_PLATING])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .build();
    let jhoira = bf(&s, P0, &JHOIRA_OF_THE_GHITU);
    let i = ability_index(&s, jhoira, "Exile a nonland card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let land_pay = Payment {
        additional: vec![AdditionalCost::Exile(forest)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, jhoira, i, vec![], land_pay).is_err());
    // A card with suspend of its own: four counters.
    let plating = s.find_in_hand(P0, &PETRIFIED_PLATING).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(plating)],
        ..Payment::from_pool()
    };
    let s2 = settle(&activate(&s, P0, jhoira, i, vec![], pay).unwrap());
    assert_eq!(
        s2.object(exiled(&s2, &PETRIFIED_PLATING))
            .unwrap()
            .counter(&CounterKind::time()),
        4
    );
    // A card without suspend gains it and comes in with haste.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::from_pool()
    };
    let mut s = settle(&activate(&s, P0, jhoira, i, vec![], pay).unwrap());
    assert_eq!(
        s.object(exiled(&s, &GRIZZLY_BEARS))
            .unwrap()
            .counter(&CounterKind::time()),
        4
    );
    for _ in 0..4 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
    }
    let s = resolve_top(&s);
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Sliver Legion: all Slivers (the opponent's too) get +1/+1 for each other
/// Sliver on the battlefield; non-Slivers don't.
#[test]
fn sliver_legion_pumps_every_sliver_by_the_others() {
    let s = Scenario::new().battlefield(P0, &[SLIVER_LEGION]).build();
    let legion = bf(&s, P0, &SLIVER_LEGION);
    assert_eq!((s.power(legion), s.toughness(legion)), (Some(7), Some(7)));
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_LEGION, MANAWEFT_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[MANAWEFT_SLIVER])
        .build();
    let legion = bf(&s, P0, &SLIVER_LEGION);
    let mine = bf(&s, P0, &MANAWEFT_SLIVER);
    let theirs = bf(&s, P1, &MANAWEFT_SLIVER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(legion), s.toughness(legion)), (Some(9), Some(9)));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(3), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}
