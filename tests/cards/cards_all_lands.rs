//! Behaviour tests for the Alliances (ALL) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Balduvian Trading Post: an untapped Mountain; {C}{R}; 1 damage to an
/// attacking creature.
#[test]
fn balduvian_trading_post_costs_a_mountain() {
    let s = Scenario::new()
        .hand(P0, &[BALDUVIAN_TRADING_POST])
        .battlefield(P0, &[FOREST])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &BALDUVIAN_TRADING_POST);
    assert!(s.find_in_graveyard(P0, &BALDUVIAN_TRADING_POST).is_some());
    let s = Scenario::new()
        .hand(P0, &[BALDUVIAN_TRADING_POST])
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &BALDUVIAN_TRADING_POST);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    let post = s.find_on_battlefield(P0, &BALDUVIAN_TRADING_POST).unwrap();
    let s = act(&s, GameAction::activate(P0, post, 1).build());
    let pool = &s.player(P0).mana_pool;
    assert_eq!(
        (pool.get(ManaType::Colorless), pool.get(ManaType::Red)),
        (1, 1)
    );

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BALDUVIAN_TRADING_POST, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let post = s.find_on_battlefield(P0, &BALDUVIAN_TRADING_POST).unwrap();
    let s = act(&attack(&s, P1, &[lions], P0), GameAction::pass(P1));
    let i = ability_index(&s, post, "1 damage");
    let shoot = |at| {
        activate(
            &s,
            P0,
            post,
            i,
            vec![Target::Object(at)],
            Payment::from_pool(),
        )
    };
    assert!(shoot(bears).is_err());
    let s = resolve_top(&shoot(lions).unwrap());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Sheltered Valley: the others you control go, not another player's; it
/// always enters. 1 life at your upkeep with three or fewer lands.
#[test]
fn sheltered_valley_replaces_the_others() {
    let s = Scenario::new()
        .hand(P0, &[SHELTERED_VALLEY])
        .battlefield(P0, &[SHELTERED_VALLEY, FOREST])
        .battlefield(P1, &[SHELTERED_VALLEY])
        .build();
    let old = s.find_on_battlefield(P0, &SHELTERED_VALLEY).unwrap();
    let s = play_land(&s, P0, &SHELTERED_VALLEY);
    let new = s.find_on_battlefield(P0, &SHELTERED_VALLEY).unwrap();
    assert_ne!(old, new);
    assert!(s.find_in_graveyard(P0, &SHELTERED_VALLEY).is_some());
    assert!(s.find_on_battlefield(P1, &SHELTERED_VALLEY).is_some());
    for (forests, life) in [(2, 21), (3, 20)] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SHELTERED_VALLEY])
            .battlefield(P0, &vec![FOREST; forests])
            .unknown_library(P0, 2)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Draw
        });
        assert_eq!(s.player(P0).life, life);
    }
}

/// Lake of the Dead: any Swamp, tapped ones too, both to enter and for
/// {B}{B}{B}{B}.
#[test]
fn lake_of_the_dead_eats_swamps() {
    let s = Scenario::new()
        .hand(P0, &[LAKE_OF_THE_DEAD])
        .battlefield(P0, &[SWAMP, FOREST])
        .battlefield_tapped(P0, &[SWAMP])
        .build();
    let s = play_land(&s, P0, &LAKE_OF_THE_DEAD);
    let Some(Decision::EnterOnlyIf { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![candidates[0]]);
    let lake = s.find_on_battlefield(P0, &LAKE_OF_THE_DEAD).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let action = GameAction::activate(P0, lake, 2)
        .payment(Payment {
            additional: vec![AdditionalCost::Sacrifice(swamp)],
            ..Payment::default()
        })
        .build();
    let s = act(&s, action);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 4);
    assert!(s.find_on_battlefield(P0, &SWAMP).is_none());
}

/// Rule 614.12: under Blood Moon these lands would have none of their
/// abilities, so nothing is sacrificed as they enter.
#[test]
fn blood_moon_stops_what_lands_do_as_they_enter() {
    for land in [SHELTERED_VALLEY, LAKE_OF_THE_DEAD] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .battlefield(P0, &[SHELTERED_VALLEY, SWAMP])
            .battlefield(P1, &[BLOOD_MOON])
            .build();
        let s = play_land(&s, P0, &land);
        assert_eq!(s.battlefield.len(), 4);
    }
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// Kjeldoran Outpost: a Plains as it enters, or it doesn't; Soldiers for
/// {1}{W}.
#[test]
fn kjeldoran_outpost_replaces_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[KJELDORAN_OUTPOST])
        .battlefield(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &KJELDORAN_OUTPOST);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert!(s.find_in_graveyard(P0, &KJELDORAN_OUTPOST).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[KJELDORAN_OUTPOST])
        .mana(P0, ManaType::White, 2)
        .build();
    let outpost = on(&s, P0, &KJELDORAN_OUTPOST);
    let s = resolve_top(&activated(&s, P0, outpost, "Create", &[], vec![]).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Soldier Token").is_some());
}

/// Thawing Glaciers: a basic land tapped, and back to the hand at cleanup.
#[test]
fn thawing_glaciers_come_home_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[THAWING_GLACIERS])
        .library(P0, &[ISLAND, SOLDEVI_EXCAVATIONS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let glaciers = on(&s, P0, &THAWING_GLACIERS);
    let s = resolve_top(&activated(&s, P0, glaciers, "Search", &[], vec![]).unwrap());
    let excavations = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &SOLDEVI_EXCAVATIONS).unwrap()],
    };
    assert!(apply(&s, excavations, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![find_in_library(&s, P0, &ISLAND).unwrap()]);
    assert!(s.object(on(&s, P0, &ISLAND)).unwrap().tapped);
    on(&s, P0, &THAWING_GLACIERS);
    let s = advance_until(&s, |s| s.turn.number == 2 || s.turn.step == Step::Cleanup);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.find_in_hand(P0, &THAWING_GLACIERS).is_some());
}
