//! Behaviour tests for the colorless Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

// ----- Skyship Weatherlight -----

/// Any number of artifact and creature cards, exiled face up (ruling); the
/// ability puts a random one of them into its owner's hand.
#[test]
fn skyship_weatherlight_exiles_cards_and_returns_them_at_random() {
    let s = pool_for(Scenario::new(), P0, "{4}{4}")
        .hand(P0, &[SKYSHIP_WEATHERLIGHT])
        .library(P0, &[GRIZZLY_BEARS, SOL_RING, LIGHTNING_BOLT, ORNITHOPTER])
        .exile(P0, &[HILL_GIANT])
        .build();
    let s = resolve_top(&choices_cast(&s, &SKYSHIP_WEATHERLIGHT, vec![]));
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (bears, ring, bolt) = (find(&GRIZZLY_BEARS), find(&SOL_RING), find(&LIGHTNING_BOLT));
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![bears, ring]);
    assert!(!s.object(exiled(&s, &GRIZZLY_BEARS)).unwrap().face_down);
    assert_eq!(s.player(P0).library.len(), 2);
    let ship = choices_on(&s, P0, &SKYSHIP_WEATHERLIGHT);
    let index = ability_index(&s, ship, "at random");
    let s = activate(&s, P0, ship, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some() || s.find_in_hand(P0, &SOL_RING).is_some()
    );
    exiled(&s, &HILL_GIANT);
}

/// Draco: {2} less per basic land type (not per land), to cast and in its
/// upkeep.
#[test]
fn costs_draco_domain() {
    let lands = [FOREST, FOREST, MOUNTAIN, STEAM_VENTS];
    // Forest, Mountain and Island: {10} to cast.
    let can = |mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &lands)
            .hand(P0, &[DRACO])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        try_cast(&s, P0, &DRACO, vec![], Payment::from_pool()).is_ok()
    };
    assert!(can(10));
    assert!(!can(9));
    // {4} in the upkeep.
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &lands)
        .battlefield(P0, &[DRACO])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let sources: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_land())
        .map(|o| o.id)
        .collect();
    let refused = pay(&s, P0, None);
    assert!(refused.find_on_battlefield(P0, &DRACO).is_none());
    let vents = s.find_on_battlefield(P0, &STEAM_VENTS).unwrap();
    let mut payment = Payment::tap(
        &sources
            .iter()
            .copied()
            .filter(|id| *id != vents)
            .collect::<Vec<_>>(),
    );
    payment
        .mana_sources
        .push(ManaSource::new(vents, 0, Some(ManaType::Blue)));
    let paid = pay(&s, P0, Some(payment));
    assert!(paid.find_on_battlefield(P0, &DRACO).is_some());
    assert!(sources.iter().all(|id| paid.object(*id).unwrap().tapped));
}

#[test]
fn stratadon_costs_less_for_each_basic_land_type() {
    let lands = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];
    let board = |lands: &[OracleId], generic: u32| {
        Scenario::new()
            .hand(P0, &[STRATADON])
            .battlefield(P0, lands)
            .mana(P0, ManaType::Colorless, generic)
            .build()
    };
    let attempt = |s: &GameState| try_cast(s, P0, &STRATADON, vec![], Payment::from_pool());
    assert!(attempt(&board(&lands, 4)).is_err());
    assert!(attempt(&board(&lands, 5)).is_ok());
    // Two Forests are one type.
    assert!(attempt(&board(&[FOREST, FOREST], 8)).is_err());
    let s = resolve_stack(&attempt(&board(&[FOREST, FOREST], 9)).unwrap());
    let id = s.find_on_battlefield(P0, &STRATADON).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

/// Rules 607.2a / 608.2h: Skyship Weatherlight left before its ability
/// resolved: a card it exiled is still chosen.
#[test]
fn skyship_weatherlight_returns_a_card_after_leaving() {
    let s = pool_for(Scenario::new(), P0, "{4}{4}{W}{1}")
        .hand(P0, &[SKYSHIP_WEATHERLIGHT, DISENCHANT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let s = resolve_top(&choices_cast(&s, &SKYSHIP_WEATHERLIGHT, vec![]));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let ship = choices_on(&s, P0, &SKYSHIP_WEATHERLIGHT);
    let index = ability_index(&s, ship, "at random");
    let s = activate(&s, P0, ship, index, vec![], Payment::from_pool()).unwrap();
    let s = choices_cast(&s, &DISENCHANT, vec![Target::Object(ship)]);
    assert!(s.find_on_battlefield(P0, &SKYSHIP_WEATHERLIGHT).is_none());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}
