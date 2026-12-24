//! Behaviour tests for the colorless Stronghold (STH) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Mox Diamond: only a land card will do; without one discarded it never
/// enters.
#[test]
fn mox_diamond_enters_only_if_a_land_card_is_discarded() {
    let s = Scenario::new()
        .hand(P0, &[MOX_DIAMOND, FOREST, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &MOX_DIAMOND, vec![], Payment::default()));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, wrong, &ApplyFlags::default()).is_err());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_graveyard(P0, &MOX_DIAMOND).is_some());
    let s = choose(&s, P0, vec![forest]);
    let mox = s.find_on_battlefield(P0, &MOX_DIAMOND).unwrap();
    let s = activate_for_mana(&s, P0, mox, 1, Payment::default(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Volrath's Laboratory: a 2/2 of the chosen color and type, with none of
/// the type's usual abilities (its ruling).
#[test]
fn volraths_laboratory_makes_a_plain_token() {
    let s = Scenario::new()
        .hand(P0, &[VOLRATHS_LABORATORY])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let s = cast(&s, P0, &VOLRATHS_LABORATORY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    let s = name(&option(&s, P0, blue), P0, "Bird");
    let lab = s.find_on_battlefield(P0, &VOLRATHS_LABORATORY).unwrap();
    let i = ability_index(&s, lab, "Create a 2/2");
    let s = resolve_top(&activate(&s, P0, lab, i, vec![], Payment::from_pool()).unwrap());
    let token = *s.battlefield.last().unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token && c.abilities.is_empty());
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert!(c.has_subtype("Bird"));
}

/// Portcullis: with two others there, a creature that enters is exiled until
/// Portcullis leaves, then returns to its owner; with one other, it stays.
#[test]
fn portcullis_holds_the_third_creature() {
    let position = |others: usize| {
        plenty(Scenario::new(), P0)
            .battlefield(P1, &[PORTCULLIS])
            .battlefield(P1, &vec![LLANOWAR_ELVES; others])
            .hand(P0, &[HILL_GIANT, SHATTER])
            .build()
    };
    let enter =
        |s: &GameState| resolve_stack(&cast(s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(enter(&position(1)).exile.is_empty());
    let s = enter(&position(2));
    assert_eq!(s.exile.len(), 1);
    let on = vec![Target::Object(
        s.find_on_battlefield(P1, &PORTCULLIS).unwrap(),
    )];
    let s = resolve_stack(&cast(&s, P0, &SHATTER, on, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Heartstone: {1} less for creatures' abilities, never below one mana.
#[test]
fn heartstone_never_goes_below_one_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTSTONE, PIT_IMP, ARMOR_SLIVER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let use_it = |card: &OracleId, text: &str| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        let i = ability_index(&s, id, text);
        activate(&s, P0, id, i, vec![], Payment::from_pool())
            .map(|s| s.player(P0).mana_pool.total())
    };
    assert_eq!(use_it(&ARMOR_SLIVER, "+0/+1"), Ok(0), "{{2}} costs {{1}}");
    assert_eq!(use_it(&PIT_IMP, "+1/+0"), Ok(0), "{{B}} is still {{B}}");
}

/// Jinxed Ring changes hands for a creature, and hurts whoever has it when
/// their nontoken permanents die.
#[test]
fn jinxed_ring_is_passed_on() {
    let s = Scenario::new()
        .battlefield(P0, &[JINXED_RING, HILL_GIANT])
        .build();
    let (ring, giant) = (s.battlefield[0], s.battlefield[1]);
    let i = ability_index(&s, ring, "Target opponent gains");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(giant)],
        ..Payment::default()
    };
    let on = vec![Target::Player(P1)];
    let s = resolve_stack(&activate(&s, P0, ring, i, on, payment).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.object(ring).unwrap().controller, P1);
}
