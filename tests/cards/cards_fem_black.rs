//! Behaviour tests for the black Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn thrull_champion_keeps_a_thrull_while_it_is_controlled() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[THRULL_CHAMPION])
        .battlefield(P1, &[BASAL_THRULL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let thrull = bf(&s, P1, &BASAL_THRULL);
    let s = use_ability(
        &s,
        P0,
        &THRULL_CHAMPION,
        "Gain control",
        vec![Target::Object(thrull)],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(thrull).unwrap().controller, P0);
    assert_eq!(s.power(thrull), Some(2));
    let champion = vec![Target::Object(bf(&s, P0, &THRULL_CHAMPION))];
    let s = resolve_top(&cast(&s, P0, &MURDER, champion, Payment::from_pool()));
    assert_eq!(s.object(thrull).unwrap().controller, P1);
}

#[test]
fn ebon_praetor_feeds_on_thrulls() {
    let small = || CounterKind::power_toughness(-2, -2);
    for (food, power) in [(BASAL_THRULL, 6), (GRIZZLY_BEARS, 5)] {
        let s = at_upkeep_of(
            Scenario::new().battlefield(P0, &[EBON_PRAETOR, food.clone()]),
            P0,
        );
        let s = resolve_top(&s);
        let praetor = bf(&s, P0, &EBON_PRAETOR);
        assert_eq!(s.object(praetor).unwrap().counter(&small()), 1);
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(bf(&s, P0, &food))],
            ..Payment::default()
        };
        let i = ability_index(&s, praetor, "Sacrifice a creature");
        let s = resolve_top(&activate(&s, P0, praetor, i, vec![], payment).unwrap());
        assert_eq!(s.object(praetor).unwrap().counter(&small()), 0);
        assert_eq!(s.power(praetor), Some(power));
    }
}

#[test]
fn soul_exchange_rewards_an_exiled_thrull() {
    for (soul, power) in [(BASAL_THRULL, 4), (HILL_GIANT, 2)] {
        let s = Scenario::new()
            .hand(P0, &[SOUL_EXCHANGE])
            .battlefield(P0, std::slice::from_ref(&soul))
            .graveyard(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 2)
            .build();
        let payment = Payment {
            additional: vec![AdditionalCost::Exile(bf(&s, P0, &soul))],
            ..Payment::from_pool()
        };
        let bears = vec![Target::Object(
            s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        )];
        let s = resolve_top(&cast(&s, P0, &SOUL_EXCHANGE, bears, payment));
        assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(power));
    }
}

#[test]
fn tourachs_gate_runs_out_of_time() {
    let time = || CounterKind::Named("time".into());
    for (counters, left) in [(2, true), (1, false)] {
        let s = at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[SWAMP])
                .attached(P0, &TOURACHS_GATE, P0, &SWAMP)
                .counters(P0, &TOURACHS_GATE, time(), counters),
            P0,
        );
        let s = resolve_stack(&s);
        assert_eq!(s.find_on_battlefield(P0, &TOURACHS_GATE).is_some(), left);
    }
}

#[test]
fn tourachs_chant_burns_a_forest_player_unless_a_creature_shrinks() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FOREST])
        .battlefield(P0, &[TOURACHS_CHANT])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .build();
    let s = resolve_top(&play_land(&s, P1, &FOREST));
    let burned = option(&s, P1, 1);
    assert_eq!(burned.player(P1).life, 17);
    let shrunk = option(&s, P1, 0);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let shrunk = choose(&shrunk, P1, vec![wurm]);
    assert_eq!(shrunk.player(P1).life, 20);
    assert_eq!(shrunk.power(wurm), Some(5));
}
