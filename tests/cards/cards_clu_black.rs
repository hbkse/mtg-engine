//! Behaviour tests for the black cards whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

fn first_of_type(s: &GameState, p: PlayerId, subtype: &str) -> ObjectId {
    s.permanents_controlled_by(p)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .unwrap_or_else(|| panic!("no {subtype}"))
}

fn plum_attacks(target: Option<OracleId>) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MASTERMIND_PLUM])
        .graveyard(P0, &[SOL_RING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let plum = bf(&s, P0, &MASTERMIND_PLUM);
    let s = attack(&s, P0, &[plum], P1);
    let target = target.map(|card| {
        s.find_in_graveyard(P0, &card)
            .or(s.find_in_graveyard(P1, &card))
            .unwrap()
    });
    resolve_stack(&choose_targets(
        &s,
        P0,
        target.map(Target::Object).into_iter().collect(),
    ))
}

/// Mastermind Plum: "exile up to one target card from a graveyard. If an
/// artifact card was exiled this way, create a Treasure token."
#[test]
fn mastermind_plum_exiles_a_card_and_pays_for_an_artifact() {
    let s = plum_attacks(Some(SOL_RING));
    exiled(&s, &SOL_RING);
    assert_eq!(of_type(&s, P0, "Treasure"), 1);
    let s = plum_attacks(Some(GRIZZLY_BEARS));
    exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(of_type(&s, P0, "Treasure"), 0);
    let s = plum_attacks(None);
    assert!(s.exile.is_empty());
    assert_eq!(of_type(&s, P0, "Treasure"), 0);
}

/// "Whenever you cast a spell, if mana from a Treasure was spent to cast it,
/// you draw a card and you lose 1 life."
#[test]
fn mastermind_plum_draws_for_treasure_mana() {
    for with_treasure in [true, false] {
        let s = plum_attacks(Some(SOL_RING));
        let treasure = first_of_type(&s, P0, "Treasure");
        let scenario = Scenario::new()
            .hand(P0, &[SHOCK])
            .library(P0, &[FOREST])
            .battlefield(P0, &[MOUNTAIN]);
        let s = scenario.add_to(&s);
        let source = if with_treasure {
            ManaSource::new(treasure, 0, Some(ManaType::Red))
        } else {
            ManaSource::new(bf(&s, P0, &MOUNTAIN), 0, None)
        };
        let paid = Payment {
            mana_sources: vec![source],
            ..Payment::default()
        };
        let s = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], paid);
        let s = resolve_stack(&s);
        let (drawn, life) = if with_treasure { (1, 19) } else { (0, 20) };
        assert_eq!(s.player(P0).hand.len(), drawn);
        assert_eq!(s.player(P0).life, life);
    }
}
