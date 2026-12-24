//! Aetherdrift Commander (DRC) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn energy(s: Scenario, n: u32) -> GameState {
    let mut s = s.build();
    s.player_mut(P0).set_energy(n);
    s
}

fn allowed() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    }
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Nissa, Worldsoul Speaker: landfall for {E}{E}; eight {E} instead of the
/// mana cost for a permanent spell, not for a sorcery.
#[test]
fn nissa_worldsoul_speaker_pays_for_permanent_spells() {
    let s = energy(
        Scenario::new()
            .battlefield(P0, &[NISSA_WORLDSOUL_SPEAKER])
            .hand(P0, &[FOREST, SERRA_ANGEL, SERRA_ANGEL, DIVINATION]),
        7,
    );
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], allowed()).is_err());
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).energy(), 9);
    assert!(try_cast(&s, P0, &DIVINATION, vec![], allowed()).is_err());
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], allowed()));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).energy(), 1);
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], allowed()).is_err());
}

/// Nissa, Worldsoul Speaker: an Adventure (a sorcery) isn't a permanent
/// spell, the creature on the same card is.
#[test]
fn nissa_worldsoul_speaker_and_adventures() {
    let s = energy(
        Scenario::new()
            .battlefield(P0, &[NISSA_WORLDSOUL_SPEAKER, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[GARENBRIG_CARVER_SHIELDS_MIGHT]),
        8,
    );
    let carver = s.find_in_hand(P0, &GARENBRIG_CARVER_SHIELDS_MIGHT).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let might = vec![Target::Object(bears)];
    let adventure = cast_adventure(&s, P0, carver, might, allowed());
    assert!(adventure.is_err(), "an instant");
    assert!(cast_from(&s, P0, carver, vec![], allowed()).is_ok());
}

/// Peema Trailblazer: {E} for its combat damage; exhaust once, drawing for
/// the greatest power with its new counters.
#[test]
fn peema_trailblazer_exhausts_once() {
    let s = energy(
        Scenario::new()
            .battlefield(P0, &[PEEMA_TRAILBLAZER, SERRA_ANGEL])
            .unknown_library(P0, 20),
        10,
    );
    let id = bf(&s, P0, &PEEMA_TRAILBLAZER);
    let hit = resolve_stack(&hit_unblocked(&s, id));
    assert_eq!(hit.player(P0).energy(), 13);
    let i = ability_index(&hit, id, "Exhaust");
    let s = resolve_top(&activate(&hit, P0, id, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).energy(), 7);
    assert_eq!(pt(&s, id), (5, 5));
    assert_eq!(s.player(P0).hand.len(), 5, "the counters come first");
    assert!(activate(&s, P0, id, i, vec![], Payment::default()).is_err());
}

#[test]
fn peema_trailblazer_needs_six_energy() {
    let s = energy(Scenario::new().battlefield(P0, &[PEEMA_TRAILBLAZER]), 5);
    let id = bf(&s, P0, &PEEMA_TRAILBLAZER);
    let i = ability_index(&s, id, "Exhaust");
    assert!(activate(&s, P0, id, i, vec![], Payment::default()).is_err());
}

/// Rampaging Aetherhood: {E} equal to its power each upkeep, then any
/// amount of {E} for that many counters.
#[test]
fn rampaging_aetherhood_grows_with_energy() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[RAMPAGING_AETHERHOOD])
            .counters(P0, &RAMPAGING_AETHERHOOD, CounterKind::PlusOnePlusOne, 1),
        P0,
    );
    let id = bf(&s, P0, &RAMPAGING_AETHERHOOD);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).energy(), 5);
    let paid = option(&s, P0, 3);
    assert_eq!(paid.player(P0).energy(), 1);
    assert_eq!(plus(&paid, id), 5);
    let declined = option(&s, P0, 5);
    assert_eq!(declined.player(P0).energy(), 5);
    assert_eq!(plus(&declined, id), 1);
}
