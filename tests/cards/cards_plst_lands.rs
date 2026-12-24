//! Behaviour tests for the lands whose first printing in scope is in The
//! List (PLST).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn guildless_commons_returns_a_land_you_control() {
    let s = Scenario::new()
        .hand(P0, &[GUILDLESS_COMMONS])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = play_land(&s, P0, &GUILDLESS_COMMONS);
    let commons = bf(&s, P0, &GUILDLESS_COMMONS);
    assert!(s.object(commons).unwrap().tapped);
    let s = resolve_top(&s);
    let forest = bf(&s, P0, &FOREST);
    let mut s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    s.object_mut(commons).unwrap().tapped = false;
    let mana = (0..4).find_map(|i| activate(&s, P0, commons, i, vec![], Payment::default()).ok());
    let pool = mana.unwrap().player(P0).mana_pool.clone();
    assert_eq!((pool.get(ManaType::Colorless), pool.total()), (2, 2));
}

/// With no other land it returns itself.
#[test]
fn guildless_commons_alone_returns_itself() {
    let s = Scenario::new().hand(P0, &[GUILDLESS_COMMONS]).build();
    let s = resolve_top(&play_land(&s, P0, &GUILDLESS_COMMONS));
    assert!(s.find_in_hand(P0, &GUILDLESS_COMMONS).is_some());
}

/// With one opponent it enters tapped.
#[test]
fn training_center_enters_tapped_with_one_opponent() {
    let s = Scenario::new().hand(P0, &[TRAINING_CENTER]).build();
    let s = play_land(&s, P0, &TRAINING_CENTER);
    let land = bf(&s, P0, &TRAINING_CENTER);
    assert!(s.object(land).unwrap().tapped);
}

// ----- War Room -----

/// Ruling: without a commander, its last ability can't be activated at all.
#[test]
fn war_room_only_adds_mana_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_ROOM])
        .unknown_library(P0, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let room = bf(&s, P0, &WAR_ROOM);
    let draw = ability_index(&s, room, "Draw a card");
    assert!(activate(&s, P0, room, draw, vec![], Payment::from_pool()).is_err());
    let s = activate(&s, P0, room, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 4);
}
