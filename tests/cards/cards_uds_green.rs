//! Urza's Destiny (UDS): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// `player` casts `card` at `targets`, and everything resolves.
fn play_out(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, player, card, targets, Payment::from_pool()))
}

/// The first creature card enters, the rest go to the graveyard, and the
/// Gamekeeper is exiled.
#[test]
fn gamekeeper_reveals_until_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GAMEKEEPER])
        .library(P0, &[FOREST, SOL_RING, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let it = on(&s, P0, &GAMEKEEPER);
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(it)]);
    let s = option(&s, P0, 1);
    exiled(&s, &GAMEKEEPER);
    on(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// 2 life for each destroyed, not for one that can't be.
#[test]
fn multanis_decree_gains_for_the_destroyed() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[MULTANIS_PRESENCE, HELIOD_GOD_OF_THE_SUN])
        .hand(P0, &[MULTANIS_DECREE])
        .build();
    let s = play_out(&s, P0, &MULTANIS_DECREE, vec![]);
    assert_eq!(s.player(P0).life, 24);
}

/// The creature's controller searches, whoever controls the Aura.
#[test]
fn pattern_of_rebirth_serves_the_creatures_controller() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &PATTERN_OF_REBIRTH, P1, &BEAR_CUB)
        .library(P1, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = on(&s, P1, &BEAR_CUB);
    let angel = s.player(P1).library[0];
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
    let s = option(&s, P1, 1);
    let s = choose(&s, P1, vec![angel]);
    on(&s, P1, &SERRA_ANGEL);
}
