//! Urza's Destiny (UDS): red cards.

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

/// The target and the lands with its name, not those with its type.
#[test]
fn wake_of_destruction_goes_by_name() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST, ANCIENT_TOMB])
        .hand(P0, &[WAKE_OF_DESTRUCTION])
        .build();
    let forest = on(&s, P1, &FOREST);
    let s = play_out(&s, P0, &WAKE_OF_DESTRUCTION, vec![Target::Object(forest)]);
    assert_eq!(s.battlefield.len(), 2);
    on(&s, P0, &MOUNTAIN);
    on(&s, P1, &ANCIENT_TOMB);
}

/// The creature's controller takes what the creature did.
#[test]
fn repercussion_passes_damage_on() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[REPERCUSSION])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = on(&s, P1, &BEAR_CUB);
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

/// Any number of Mountains, none included.
#[test]
fn landslide_counts_the_mountains() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P0, &[LANDSLIDE])
        .build();
    let s = play_out(&s, P0, &LANDSLIDE, vec![Target::Player(P1)]);
    let mountains: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(MOUNTAIN))
        .collect();
    assert_eq!(choose(&s, P0, mountains).player(P1).life, 18);
    assert_eq!(choose(&s, P0, vec![]).player(P1).life, 20);
}
