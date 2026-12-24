//! Behaviour tests for the black cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The tapped Powerstone tokens P0 controls.
fn powerstones(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.tapped)
        .filter(|o| o.card.name == "Powerstone Token")
        .count()
}

#[test]
fn terisiares_devastation_makes_powerstones_and_counts_them() {
    let s = Scenario::new()
        .hand(P0, &[TERISIARES_DEVASTATION])
        .battlefield(P0, &[SOL_RING, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, SOL_RING])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TERISIARES_DEVASTATION,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(powerstones(&s), 2);
    // Three artifacts: -3/-3 for all creatures.
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (1, 1));
}

#[test]
fn wreck_hunter_counts_nonland_cards_put_there_from_the_battlefield_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[WRECK_HUNTER, MURDER, MURDER, STONE_RAIN])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[SOL_RING])
        .mana(P0, ManaType::Black, 20)
        .mana(P0, ManaType::Red, 3)
        .build();
    let kill = |s: &GameState, spell: &OracleId, what: &OracleId| {
        let target = vec![Target::Object(bf(s, P1, what))];
        resolve_top(&cast(s, P0, spell, target, Payment::from_pool()))
    };
    let s = kill(&s, &STONE_RAIN, &FOREST);
    let s = kill(&s, &MURDER, &HILL_GIANT);
    let s = kill(&s, &MURDER, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &WRECK_HUNTER, vec![], Payment::from_pool()));
    let theirs = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(powerstones(&theirs), 2, "not the land, nor the old card");
    let mine = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(powerstones(&mine), 0, "spells didn't come from there");
}

/// Wire Surgeons: artifact creature cards in your graveyard have encore for
/// their mana cost; no other card does.
#[test]
fn wire_surgeons_wire_up_the_dead() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WIRE_SURGEONS])
        .graveyard(P0, &[JUGGERNAUT, GRIZZLY_BEARS, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let has = |c: &OracleId| {
        let card = s.find_in_graveyard(P0, c).unwrap();
        let mut all = s.abilities_of(card).into_iter();
        all.any(|a| matches!(a, Ability::Encore(_)))
    };
    assert!(has(&JUGGERNAUT) && !has(&GRIZZLY_BEARS) && !has(&SOL_RING));
    let before = s.player(P0).mana_pool.total();
    let s = activate_from_graveyard(&s, P0, &JUGGERNAUT, "Encore", Payment::from_pool());
    assert_eq!(before - s.player(P0).mana_pool.total(), 4);
    let s = resolve_top(&s);
    exiled(&s, &JUGGERNAUT);
    let token = bf(&s, P0, &JUGGERNAUT);
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[token], P1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.find_on_battlefield(P0, &JUGGERNAUT).is_none());
}
