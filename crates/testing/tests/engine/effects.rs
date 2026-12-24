//! What resolving effects do: mass destruction and damage, excess damage,
//! sacrifice, life costs, Food, and last known information (608.2h).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn mass_removal_and_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, AEGIS_TURTLE])
        .hand(P0, &[DAY_OF_JUDGMENT])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::tap(&lands),
    ));
    assert!(s.creatures_controlled_by(P0).is_empty());
    assert!(s.creatures_controlled_by(P1).is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, BEAR_CUB])
        .battlefield(P1, &[HEALERS_HAWK, AEGIS_TURTLE])
        .hand(P0, &[SEISMIC_RUPTURE])
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_RUPTURE,
        vec![],
        Payment::tap(&lands),
    ));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_none(),
        "2 damage kills a 2/2"
    );
    assert!(
        s.find_on_battlefield(P1, &HEALERS_HAWK).is_some(),
        "flying is spared"
    );
    let turtle = s.find_on_battlefield(P1, &AEGIS_TURTLE).unwrap();
    assert_eq!(s.object(turtle).unwrap().damage, 2);
}

#[test]
fn excess_damage_makes_goblins() {
    // Goblin Negotiation with X = 5 on a 2/2: 3 excess (rule 120.4a).
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 7])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GOBLIN_NEGOTIATION])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GOBLIN_NEGOTIATION,
        vec![Target::Object(bear)],
        5,
        Payment::tap(&mountains),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Goblin Token")
            .count(),
        3
    );
}

#[test]
fn sacrificed_creatures_toughness() {
    // Tribute to Hunger: the opponent's only creature is sacrificed; you gain
    // life equal to its toughness (last known information, 608.2h).
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TRIBUTE_TO_HUNGER])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRIBUTE_TO_HUNGER,
        vec![Target::Player(P1)],
        Payment::tap(&swamps),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn last_known_power_after_sacrificing_as_a_cost() {
    // Heartfire Immolator deals damage equal to its power after being sacrificed.
    let s = Scenario::new()
        .battlefield(P0, &[HEARTFIRE_IMMOLATOR, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let immolator = s.find_on_battlefield(P0, &HEARTFIRE_IMMOLATOR).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            immolator,
            1,
            vec![Target::Object(bear)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "took 2 damage"
    );
}

#[test]
fn feed_the_swarm_costs_life_equal_to_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[FEED_THE_SWARM])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let my_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &FEED_THE_SWARM,
        vec![Target::Object(angel)],
        Payment::tap(&swamps),
    ));
    assert!(s2.object(angel).is_none());
    assert_eq!(s2.player(P0).life, 15, "Serra Angel has mana value 5");
    // Only an opponent's permanent is a legal target.
    let _ = my_bear;
    let s3 = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, BEAR_CUB])
        .hand(P0, &[FEED_THE_SWARM])
        .build();
    let bear = s3.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s3.find_in_hand(P0, &FEED_THE_SWARM).unwrap();
    let swamps = s3.find_all_on_battlefield(P0, &SWAMP);
    let err = apply(
        &s3,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::tap(&swamps))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }));
}

#[test]
fn food_token_can_be_sacrificed_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BAKE_INTO_A_PIE])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BAKE_INTO_A_PIE,
        vec![Target::Object(bear)],
        Payment::tap(&swamps[..4]),
    ));
    assert!(s.object(bear).is_none());
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    assert!(s.object(food).unwrap().card.is_token);
    // {2}, {T}, Sacrifice: gain 3 life, paying {2} with the two remaining Swamps.
    let s = apply(
        &s,
        GameAction::activate(P0, food, 0)
            .payment(Payment::tap(&swamps[4..]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(
        s.object(food).is_none(),
        "sacrificed as a cost, and tokens cease to exist"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}
