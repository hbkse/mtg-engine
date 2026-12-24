//! Urza's Saga (USG): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// The revealed card is played for nothing while it stays on top.
#[test]
fn temporal_aperture_plays_the_revealed_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TEMPORAL_APERTURE])
        .library(P0, &[HILL_GIANT, HILL_GIANT, HILL_GIANT])
        .build();
    let aperture = on(&s, P0, &TEMPORAL_APERTURE);
    let s = resolve_top(&activate(&s, P0, aperture, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.top_card_revealed(P0));
    let top = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, top, vec![], free()).unwrap());
    on(&s, P0, &HILL_GIANT);
    assert!(!s.top_card_revealed(P0));
    let next = s.player(P0).library[0];
    assert!(cast_from(&s, P0, next, vec![], free()).is_err());
}

/// Cycling costs {2} less for its controller only.
#[test]
fn fluctuator_makes_cycling_cheap() {
    let s = Scenario::new()
        .battlefield(P0, &[FLUCTUATOR])
        .hand(P0, &[DRIFTING_MEADOW])
        .hand(P1, &[DRIFTING_MEADOW])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let cycle = |s: &GameState, p| {
        let card = s.find_in_hand(p, &DRIFTING_MEADOW).unwrap();
        let index = ability_index(s, card, "cycling");
        activate(s, p, card, index, vec![], Payment::default())
    };
    let mine = cycle(&s, P0).unwrap();
    assert!(mine.find_in_graveyard(P0, &DRIFTING_MEADOW).is_some());
    assert!(cycle(&act(&s, GameAction::pass(P0)), P1).is_err());
}

/// The creature is back at the next end step, if another creature was there
/// as it died.
#[test]
fn lifeline_returns_the_creature() {
    for (others, back) in [(vec![HILL_GIANT], true), (vec![], false)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[LIFELINE])
            .battlefield(P0, &others)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let bear = on(&s, P1, &BEAR_CUB);
        let s = resolve_stack(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
        let s = through_end_step(&s);
        assert_eq!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), back);
    }
}

/// Two mana that casts no spell but pays for an ability.
#[test]
fn thran_turbine_doesnt_cast_spells() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P0, &[THRAN_TURBINE, DRAGON_BLOOD, WHETSTONE])
        .hand(P0, &[MEMNITE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = option(&resolve_top(&to_upkeep_trigger(&s)), P0, 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let units = &s.player(P0).mana_pool.units;
    assert!(units.iter().all(|u| u.restriction.is_some()));
}

/// The creature with the least toughness on either side; its controller
/// picks among those tied.
#[test]
fn purging_scythe_hits_the_least_toughness() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P0, &[PURGING_SCYTHE, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_stack(&to_upkeep_trigger(&s));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![on(&s, P1, &BEAR_CUB)])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// A creature with power greater than its controller's hand goes back.
#[test]
fn noetic_scales_compares_power_with_the_hand() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P1, &[NOETIC_SCALES])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .unknown_hand(P0, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_stack(&to_upkeep_trigger(&s));
    on(&s, P0, &BEAR_CUB);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Whoever doesn't pay 2 life returns a permanent.
#[test]
fn umbilicus_takes_life_or_a_permanent() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P1, &[UMBILICUS])
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s));
    let paid = pay(&s, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).life, 18);
    let s = pay(&s, P0, None);
    let s = choose(&s, P0, vec![on(&s, P0, &FOREST)]);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 1));
}

/// A permanent for each counter, of each player's own choice.
#[test]
fn smokestack_takes_a_permanent_for_each_counter() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[SMOKESTACK])
        .counters(P0, &SMOKESTACK, CounterKind::Named("soot".into()), 2)
        .battlefield(P1, &[FOREST, FOREST, BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s));
    let forests: Vec<ObjectId> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| *id != on(&s, P1, &BEAR_CUB))
        .collect();
    let s = choose(&s, P1, forests);
    assert_eq!(s.permanents_controlled_by(P1), [on(&s, P1, &BEAR_CUB)]);
}

/// Sacrificed at any end step its controller has no creatures.
#[test]
fn thran_quarry_needs_a_creature() {
    for (creatures, stays) in [(vec![BEAR_CUB], true), (vec![], false)] {
        let s = Scenario::new()
            .battlefield(P0, &[THRAN_QUARRY])
            .battlefield(P0, &creatures)
            .active_player(P1)
            .build();
        let s = through_end_step(&s);
        assert_eq!(s.find_on_battlefield(P0, &THRAN_QUARRY).is_some(), stays);
    }
}

/// Karn turns an artifact into a creature as big as its mana value, and one
/// of mana value 0 dies.
#[test]
fn karn_animates_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KARN_SILVER_GOLEM, SMOKESTACK])
        .build();
    let karn = on(&s, P0, &KARN_SILVER_GOLEM);
    let it = on(&s, P0, &SMOKESTACK);
    let index = ability_index(&s, karn, "Target noncreature");
    let s = activate(
        &s,
        P0,
        karn,
        index,
        vec![Target::Object(it)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.is_creature(it));
    assert_eq!((s.power(it), s.toughness(it)), (Some(4), Some(4)));
}

/// It attacks this turn, once.
#[test]
fn mobile_fort_attacks_for_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOBILE_FORT])
        .build();
    let fort = on(&s, P0, &MOBILE_FORT);
    let index = ability_index(&s, fort, "+3/-1");
    let s = activate(&s, P0, fort, index, vec![], Payment::from_pool()).unwrap();
    assert!(activate(&s, P0, fort, index, vec![], Payment::from_pool()).is_err());
    let s = to_declare_attackers(&resolve_top(&s));
    assert!(try_declare_attack(&s, P0, &[fort], P1).is_ok());
    assert_eq!(s.power(fort), Some(3));
}
