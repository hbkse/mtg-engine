//! Behaviour tests for the Teenage Mutant Ninja Turtles (TMT) lands: the
//! gain lands and the utility lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const ALL_COLORS: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

/// A gain land: it enters tapped, its enters trigger gains 1 life, and it
/// taps for exactly its two colors.
fn gain_land(land: OracleId, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&land))
        .build();
    let s = play_land(&s, P0, &land);
    let id = s.find_on_battlefield(P0, &land).unwrap();
    assert!(s.object(id).unwrap().tapped, "{land} enters tapped");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21, "you gain 1 life");
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let index = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    for color in ALL_COLORS {
        let result = activate_for_mana(&s, P0, id, index, Payment::from_pool(), color);
        if colors.contains(&color) {
            let next = result.unwrap_or_else(|e| panic!("{land} for {color:?}: {e}"));
            assert_eq!(next.player(P0).mana_pool.get(color), 1);
        } else {
            assert!(result.is_err(), "{land} can't make {color:?}");
        }
    }
}

#[test]
fn dimension_x() {
    gain_land(DIMENSION_X, [ManaType::Red, ManaType::White]);
}

#[test]
fn foot_headquarters() {
    gain_land(FOOT_HEADQUARTERS, [ManaType::White, ManaType::Black]);
}

#[test]
fn illegitimate_business() {
    gain_land(ILLEGITIMATE_BUSINESS, [ManaType::Black, ManaType::Green]);
}

#[test]
fn mutant_town() {
    gain_land(MUTANT_TOWN, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn tcri_building() {
    gain_land(TCRI_BUILDING, [ManaType::Blue, ManaType::Red]);
}

/// Escape Tunnel's first ability: sacrificed, it fetches a basic land
/// tapped.
#[test]
fn escape_tunnel_fetches_a_basic_land_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ESCAPE_TUNNEL])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let tunnel = s.find_on_battlefield(P0, &ESCAPE_TUNNEL).unwrap();
    let index = ability_index(&s, tunnel, "Search your library");
    let s = resolve_top(&activate(&s, P0, tunnel, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ESCAPE_TUNNEL).is_none());
    let forest = *s
        .player(P0)
        .library
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

/// Escape Tunnel's second ability: a creature with power 2 or less can't
/// be blocked; one with power 3 can't be targeted.
#[test]
fn escape_tunnel_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[ESCAPE_TUNNEL, BEAR_CUB, SERRA_ANGEL])
        .build();
    let tunnel = s.find_on_battlefield(P0, &ESCAPE_TUNNEL).unwrap();
    let bears = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, tunnel, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            tunnel,
            index,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "power 3 is too big"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tunnel,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &ESCAPE_TUNNEL).is_none());
    assert!(s.cant_be_blocked(bears));
}

/// Northampton Farm: exile a creature you own with it, then sacrifice it to
/// return a creature card exiled with it to the battlefield and each other
/// card to its owner's hand.
#[test]
fn northampton_farm_exiles_and_returns_its_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NORTHAMPTON_FARM, PLAINS, PLAINS, BEAR_CUB, SERRA_ANGEL],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let farm = s.find_on_battlefield(P0, &NORTHAMPTON_FARM).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bears = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let exile = ability_index(&s, farm, "Exile target creature you own");
    let exile_one = |s: &GameState, target: ObjectId| {
        activate(
            s,
            P0,
            farm,
            exile,
            vec![Target::Object(target)],
            Payment::tap(&plains[..1]),
        )
    };
    assert!(exile_one(&s, lions).is_err(), "only a creature you own");
    let s = resolve_top(&exile_one(&s, bears).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = resolve_top(&exile_one(&s, giant).unwrap());
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let back = ability_index(&s, farm, "Sacrifice this land");
    let s = resolve_top(&activate(&s, P0, farm, back, vec![], Payment::tap(&plains)).unwrap());
    let giant_card = exiled(&s, &SERRA_ANGEL);
    let s = choose(&s, P0, vec![giant_card]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.exile.is_empty());
}

/// Turtle Lair: its restricted mana casts a Ninja spell but not another
/// spell; its last ability makes a Ninja or Turtle unblockable.
#[test]
fn turtle_lair_mana_casts_only_ninjas_and_turtles() {
    let s = Scenario::new()
        .battlefield(P0, &[TURTLE_LAIR])
        .hand(P0, &[LEONARDO_BIG_BROTHER, INFESTATION_SAGE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lair = s.find_on_battlefield(P0, &TURTLE_LAIR).unwrap();
    let black = activate_for_mana(&s, P0, lair, 1, Payment::from_pool(), ManaType::Black).unwrap();
    assert!(
        try_cast(&black, P0, &INFESTATION_SAGE, vec![], Payment::from_pool()).is_err(),
        "an Elf can't be cast with it"
    );
    let white = activate_for_mana(&s, P0, lair, 1, Payment::from_pool(), ManaType::White).unwrap();
    let s = resolve_top(&cast(
        &white,
        P0,
        &LEONARDO_BIG_BROTHER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &LEONARDO_BIG_BROTHER).is_some());
}

#[test]
fn turtle_lair_makes_a_ninja_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[TURTLE_LAIR, LEONARDO_BIG_BROTHER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let lair = s.find_on_battlefield(P0, &TURTLE_LAIR).unwrap();
    let leo = s.find_on_battlefield(P0, &LEONARDO_BIG_BROTHER).unwrap();
    let bears = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, lair, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            lair,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a Bear is no Ninja or Turtle"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lair,
            index,
            vec![Target::Object(leo)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.cant_be_blocked(leo));
}
