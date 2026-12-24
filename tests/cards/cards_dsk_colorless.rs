//! Behaviour tests for the colorless, artifact and land Duskmourn: House of
//! Horror (DSK) cards: each test casts, activates, triggers or attacks with
//! the card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cursed Windbreaker: "When this Equipment enters, manifest dread, then
/// attach this Equipment to that creature. Equipped creature has flying."
#[test]
fn cursed_windbreaker_manifests_dread_and_attaches_to_it() {
    let s = Scenario::new()
        .hand(P0, &[CURSED_WINDBREAKER])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &CURSED_WINDBREAKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let top_two: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, vec![top_two[0]]);
    let manifested = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().face_down)
        .expect("a manifested creature");
    let equipment = s.find_on_battlefield(P0, &CURSED_WINDBREAKER).unwrap();
    assert_eq!(s.object(equipment).unwrap().attached_to, Some(manifested));
    assert!(s.has_keyword(manifested, Keyword::Flying));
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(2), Some(2))
    );
}

/// Abandoned Campground: "This land enters tapped unless a player has 13 or
/// less life. {T}: Add {W} or {U}." Both players above 13: tapped.
#[test]
fn abandoned_campground_enters_tapped_when_everyone_has_more_than_13_life() {
    let s = Scenario::new()
        .hand(P0, &[ABANDONED_CAMPGROUND])
        .life(P0, 14)
        .life(P1, 20)
        .build();
    let s = play_land(&s, P0, &ABANDONED_CAMPGROUND);
    let land = s.find_on_battlefield(P0, &ABANDONED_CAMPGROUND).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

/// A player (you or an opponent) at 13 or less life: it enters untapped.
#[test]
fn abandoned_campground_enters_untapped_when_a_player_has_13_or_less() {
    for (mine, theirs) in [(13, 20), (20, 13), (1, 1)] {
        let s = Scenario::new()
            .hand(P0, &[ABANDONED_CAMPGROUND])
            .life(P0, mine)
            .life(P1, theirs)
            .build();
        let s = play_land(&s, P0, &ABANDONED_CAMPGROUND);
        let land = s.find_on_battlefield(P0, &ABANDONED_CAMPGROUND).unwrap();
        assert!(!s.object(land).unwrap().tapped, "{mine} vs {theirs}");
    }
}

/// Its mana ability offers {W} or {U}.
#[test]
fn abandoned_campground_taps_for_white_or_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[ABANDONED_CAMPGROUND])
        .build();
    let land = s.find_on_battlefield(P0, &ABANDONED_CAMPGROUND).unwrap();
    let choices = (0..4)
        .map(|i| s.mana_choices(land, i))
        .find(|c| !c.is_empty())
        .expect("a mana ability");
    assert!(choices.contains(&ManaType::White) && choices.contains(&ManaType::Blue));
    assert_eq!(choices.len(), 2);
}

/// Found Footage: "You may look at face-down creatures your opponents
/// control any time."
#[test]
fn found_footage_lets_you_look_at_opponents_face_down_creatures() {
    let manifest = CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .card_in_hand(P1, manifest)
        .library(P1, &[BEAR_CUB, ISLAND])
        .active_player(P1)
        .build();
    let card = s.find_in_hand_named(P1, "Test Manifest").unwrap();
    let s = cast_from(&s, P1, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert!(!s.visible_to(id, P0));
    let s = Scenario::new().battlefield(P0, &[FOUND_FOOTAGE]).add_to(&s);
    assert!(s.visible_to(id, P0));
}

/// Found Footage: "{2}, Sacrifice this artifact: Surveil 2, then draw a
/// card."
#[test]
fn found_footage_surveils_then_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUND_FOOTAGE, ISLAND, ISLAND])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .build();
    let footage = s.find_on_battlefield(P0, &FOUND_FOOTAGE).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, footage, "Surveil 2");
    let s = activate(&s, P0, footage, index, vec![], Payment::tap(&islands)).unwrap();
    assert!(s.find_in_graveyard(P0, &FOUND_FOOTAGE).is_some());
    let s = resolve_top(&s);
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Keys to the House: "{3}, {T}, Sacrifice this artifact: Lock or unlock a
/// door of target Room you control. Activate only as a sorcery." On a
/// fully locked Room the only change is unlocking one of its doors (rule
/// 709.5f): the player chooses which, and its unlock ability triggers
/// (709.5h).
#[test]
fn keys_to_the_house_unlocks_a_door() {
    let s = Scenario::new()
        .battlefield(P0, &[KEYS_TO_THE_HOUSE, SURGICAL_SUITE_HOSPITAL_ROOM])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let keys = s.find_on_battlefield(P0, &KEYS_TO_THE_HOUSE).unwrap();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let i = ability_index(&s, keys, "Lock or unlock");
    let s = activate(
        &s,
        P0,
        keys,
        i,
        vec![Target::Object(room)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        s.find_on_battlefield(P0, &KEYS_TO_THE_HOUSE).is_none(),
        "sacrificed"
    );
    let s = resolve_top(&s);
    // 0: unlock Surgical Suite; 1: unlock Hospital Room.
    let s = option(&s, P0, 0);
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Left]);
    let bear = s.player(P0).graveyard[0];
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Keys to the House's first ability: "{1}, {T}, Sacrifice this artifact:
/// Search your library for a basic land card, reveal it, put it into your
/// hand, then shuffle."
#[test]
fn keys_to_the_house_finds_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[KEYS_TO_THE_HOUSE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let keys = s.find_on_battlefield(P0, &KEYS_TO_THE_HOUSE).unwrap();
    let i = ability_index(&s, keys, "basic land");
    let s = resolve_top(&activate(&s, P0, keys, i, vec![], Payment::from_pool()).unwrap());
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}
