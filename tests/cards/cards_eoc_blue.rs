//! Edge of Eternities Commander (EOC) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

fn insight_engine(charges: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[INSIGHT_ENGINE])
        .counters(P0, &INSIGHT_ENGINE, charge(), charges)
        .hand(P1, &[SMASH_TO_SMITHEREENS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    use_ability(&s, P0, &INSIGHT_ENGINE, "charge", vec![]).unwrap()
}

/// Insight Engine: a charge counter, then a card for each one on it.
#[test]
fn insight_engine_draws_for_its_charge_counters() {
    let s = resolve_top(&insight_engine(0));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&insight_engine(2));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Insight Engine's ruling: gone before it resolves, no counter is put on
/// it, and it draws for the counters it last had.
#[test]
fn insight_engine_destroyed_in_response() {
    let s = insight_engine(2);
    let id = bf(&s, P0, &INSIGHT_ENGINE);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SMASH_TO_SMITHEREENS,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &INSIGHT_ENGINE).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Uthros Research Craft: at 3+ artifact spells draw a card and charge it;
/// at 12+ it's a flying creature with +1/+0 for each artifact you control.
#[test]
fn uthros_research_craft_stations_up() {
    let build = |n| {
        Scenario::new()
            .battlefield(P0, &[UTHROS_RESEARCH_CRAFT, SOL_RING])
            .counters(P0, &UTHROS_RESEARCH_CRAFT, charge(), n)
            .hand(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .unknown_library(P0, 3)
            .build()
    };
    let two = cast(&build(2), P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(two.stack.len(), 1);
    let s = build(11);
    let id = bf(&s, P0, &UTHROS_RESEARCH_CRAFT);
    assert!(!s.is_creature(id));
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "not an artifact spell");
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.object(id).unwrap().counter(&charge()), 12);
    assert_eq!(pt(&s, id), (2, 8), "itself and the Ring");
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, id), (3, 8));
}
