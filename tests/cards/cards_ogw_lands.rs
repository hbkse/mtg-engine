//! Behaviour tests for the Oath of the Gatewatch (OGW) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn use_land(s: &GameState, land: ObjectId, fragment: &str, t: Vec<Target>) -> GameState {
    let i = ability_index(s, land, fragment);
    activate(s, P0, land, i, t, Payment::from_pool()).unwrap()
}

// ----- Manlands -----

#[test]
fn hissing_quagmire_and_needle_spires_become_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HISSING_QUAGMIRE, NEEDLE_SPIRES])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let h = bf(&s, P0, &HISSING_QUAGMIRE);
    let n = bf(&s, P0, &NEEDLE_SPIRES);
    let s = settle(&use_land(&s, h, "becomes a 2/2", vec![]));
    assert_eq!((s.power(h), s.toughness(h)), (Some(2), Some(2)));
    assert!(s.has_keyword(h, Keyword::Deathtouch));
    let s = settle(&use_land(&s, n, "becomes a 2/1", vec![]));
    assert_eq!((s.power(n), s.toughness(n)), (Some(2), Some(1)));
    assert!(s.has_keyword(n, Keyword::DoubleStrike));
}

#[test]
fn wandering_fumarole_can_switch_its_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERING_FUMAROLE])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let l = bf(&s, P0, &WANDERING_FUMAROLE);
    let s = settle(&use_land(&s, l, "becomes a 1/4", vec![]));
    assert_eq!((s.power(l), s.toughness(l)), (Some(1), Some(4)));
    let last = s.abilities_of(l).len() - 1;
    let s = settle(&activate(&s, P0, l, last, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(l), s.toughness(l)), (Some(4), Some(1)));
}

// ----- Crumbling Vestige -----

#[test]
fn crumbling_vestige_enters_tapped_and_adds_a_mana() {
    let s = Scenario::new().hand(P0, &[CRUMBLING_VESTIGE]).build();
    let s = play_land(&s, P0, &CRUMBLING_VESTIGE);
    assert!(s.object(bf(&s, P0, &CRUMBLING_VESTIGE)).unwrap().tapped);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

// ----- Holdout Settlement -----

#[test]
fn holdout_settlement_taps_a_creature_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLDOUT_SETTLEMENT, BEAR_CUB])
        .hand(P0, &[EXPEDITION_ENVOY])
        .build();
    let l = bf(&s, P0, &HOLDOUT_SETTLEMENT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = s
        .abilities_of(l)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .nth(1)
        .unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, l, i)
            .payment(Payment {
                additional: vec![AdditionalCost::Tap(vec![cub])],
                ..Payment::default()
            })
            .mana_choice(ManaType::White)
            .build(),
    );
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

// ----- Mirrorpool -----

#[test]
fn mirrorpool_copies_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRORPOOL, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let l = bf(&s, P0, &MIRRORPOOL);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&use_land(&s, l, "copy of target creature", vec![obj(cub)]));
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Bear Cub")
            .count(),
        2
    );
    assert!(s.find_in_graveyard(P0, &MIRRORPOOL).is_some());
}

// ----- Ruins of Oran-Rief -----

#[test]
fn ruins_of_oran_rief_counters_a_colorless_creature_that_entered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RUINS_OF_ORAN_RIEF, ELDRAZI_DEVASTATOR])
        .hand(P0, &[ENDLESS_ONE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ruins = bf(&s, P0, &RUINS_OF_ORAN_RIEF);
    // The Devastator started the turn there (it's from the Scenario): fresh
    // creature cast now.
    let s = settle(&cast_x(
        &s,
        P0,
        &ENDLESS_ONE,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let one = bf(&s, P0, &ENDLESS_ONE);
    // Enters tapped: needs untapping in a scenario; use the target check.
    let mut s = s;
    s.object_mut(ruins).unwrap().tapped = false;
    let s = settle(&use_land(&s, ruins, "+1/+1 counter", vec![obj(one)]));
    assert_eq!(s.power(one), Some(2));
}

// ----- Sea Gate Wreckage -----

#[test]
fn sea_gate_wreckage_draws_only_with_an_empty_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SEA_GATE_WRECKAGE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .build();
    let l = bf(&s, P0, &SEA_GATE_WRECKAGE);
    let i = ability_index(&s, l, "Draw a card");
    assert!(activate(&s, P0, l, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[SEA_GATE_WRECKAGE])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 5)
        .build();
    let l = bf(&s, P0, &SEA_GATE_WRECKAGE);
    let s = settle(&use_land(&s, l, "Draw a card", vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
}
