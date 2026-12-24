//! Behaviour tests for the colorless Arabian Nights (ARN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// City in a Bottle: other Arabian Nights permanents, by name, are
/// sacrificed by their controllers, tokens aren't, nor is it; nobody can
/// cast such spells or play such lands.
#[test]
fn city_in_a_bottle_rids_the_game_of_arabian_nights() {
    let token = {
        let mut c = CardDefinition::creature_token("Bird Maiden", &[], &["Bird"], 1, 2);
        c.is_token = true;
        c
    };
    let s = Scenario::new()
        .hand(P0, &[CITY_IN_A_BOTTLE, CITY_OF_BRASS, FOREST, KIRD_APE])
        .battlefield(P0, &[BIRD_MAIDEN, GRIZZLY_BEARS])
        .battlefield(P1, &[DESERT, ISLAND])
        .permanent(P1, token)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CITY_IN_A_BOTTLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "a state trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BIRD_MAIDEN).is_some());
    assert!(s.find_in_graveyard(P1, &DESERT).is_some());
    assert_eq!(s.battlefield.len(), 4, "itself, Bears, Island, the token");
    assert!(s.stack.is_empty());
    assert!(try_cast(&s, P0, &KIRD_APE, vec![], Payment::from_pool()).is_err());
    let city = s.find_in_hand(P0, &CITY_OF_BRASS).unwrap();
    let land = GameAction::play_land(P0, city).build();
    assert!(apply(&s, land, &ApplyFlags::default()).is_err());
    play_land(&s, P0, &FOREST);
}

#[test]
fn pyramids_saves_a_land_once() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[STONE_RAIN, STONE_RAIN])
        .battlefield(P0, &[PYRAMIDS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 6)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = act(&s, GameAction::pass(P1));
    let pyramids = bf(&s, P0, &PYRAMIDS);
    let s = act(
        &s,
        GameAction::activate(P0, pyramids, 0)
            .mode(1)
            .targets(vec![Target::Object(forest)])
            .payment(Payment::from_pool())
            .build(),
    );
    let mut s = resolve_top(&s);
    for alive in [true, false] {
        s = resolve_top(&cast(
            &s,
            P1,
            &STONE_RAIN,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        ));
        assert_eq!(s.find_on_battlefield(P0, &FOREST).is_some(), alive);
    }
}

#[test]
fn ring_of_maruf_replaces_the_next_draw() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[RING_OF_MARUF])
        .sideboard(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &RING_OF_MARUF, "outside the game", vec![]).unwrap());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let mut s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    if let Some(Decision::EffectChoice { .. }) = &s.pending {
        s = option(&s, P0, 0);
    }
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    // One card from outside, one drawn.
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn sandals_of_abdallah_break_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[SANDALS_OF_ABDALLAH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let target = vec![Target::Object(bears)];
    let s = resolve_top(
        &use_ability(&s, P0, &SANDALS_OF_ABDALLAH, "islandwalk", target.clone()).unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Islandwalk));
    let s = resolve_stack(&cast(&s, P0, &SHOCK, target, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SANDALS_OF_ABDALLAH).is_none());
}
