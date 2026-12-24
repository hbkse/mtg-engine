//! Behaviour tests for the red cards of the Jurassic World Collection
//! (REX): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The postcombat main phase after `attacker` hit P1, with Hunting
/// Velociraptor on the battlefield and {2}{R} in the pool.
fn after_a_hit(attacker: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[HUNTING_VELOCIRAPTOR, HILL_GIANT, WOODLAND_CHANGELING])
        .hand(P0, &[COLOSSAL_DREADMAW, CRAW_WURM, WOODLAND_CHANGELING])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, attacker));
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    s.players[0].mana_pool.add(ManaType::Red, 3);
    s
}

fn prowled() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// Hunting Velociraptor: "Dinosaur spells you cast have prowl {2}{R}": once
/// a Dinosaur dealt combat damage to a player, whatever became of it.
#[test]
fn hunting_velociraptor_gives_dinosaur_spells_prowl() {
    let s = after_a_hit(&HUNTING_VELOCIRAPTOR);
    assert!(try_cast(&s, P0, &CRAW_WURM, vec![], prowled()).is_err());
    let s = resolve_top(&cast(&s, P0, &COLOSSAL_DREADMAW, vec![], prowled()));
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_some());
}

/// Not when only a Giant did; a changeling is a Dinosaur too (702.76a).
#[test]
fn hunting_velociraptor_prowl_needs_a_dinosaurs_damage() {
    let s = after_a_hit(&HILL_GIANT);
    assert!(try_cast(&s, P0, &COLOSSAL_DREADMAW, vec![], prowled()).is_err());
    let s = after_a_hit(&WOODLAND_CHANGELING);
    let s = resolve_top(&cast(&s, P0, &COLOSSAL_DREADMAW, vec![], prowled()));
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_some());
}

/// What the client offers for a Dinosaur spell: the prowl cost it was given.
#[test]
fn hunting_velociraptor_offers_the_prowl_cost() {
    let s = after_a_hit(&HUNTING_VELOCIRAPTOR);
    let dreadmaw = s.find_in_hand(P0, &COLOSSAL_DREADMAW).unwrap();
    let info = mtg_engine::queries::cast_info(&s, dreadmaw, false).unwrap();
    assert_eq!(info.alternative.as_deref(), Some("{2}{R}"));
}

/// Rule 702.73a: a changeling spell is a Dinosaur spell.
#[test]
fn hunting_velociraptor_gives_changeling_spells_prowl() {
    let s = after_a_hit(&HUNTING_VELOCIRAPTOR);
    let s = resolve_top(&cast(&s, P0, &WOODLAND_CHANGELING, vec![], prowled()));
    assert!(s.player(P0).mana_pool.is_empty());
}
