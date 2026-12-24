//! Behaviour tests for the blue Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn merseine_is_worn_down_by_the_creatures_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &MERSEINE, P1, &GRIZZLY_BEARS)
        .counters(P0, &MERSEINE, CounterKind::Named("net".into()), 1)
        .mana(P1, ManaType::Green, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let merseine = s.find_on_battlefield(P0, &MERSEINE).unwrap();
    let net = CounterKind::Named("net".into());
    let i = ability_index(&s, merseine, "Remove a net counter");
    let paid = activate(&s, P1, merseine, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(paid.player(P1).mana_pool.units.len(), 1);
    assert!(activate(&paid, P1, merseine, i, vec![], Payment::from_pool()).is_err());
    let paid = resolve_top(&paid);
    assert_eq!(paid.object(merseine).unwrap().counter(&net), 0);
    // Not its own controller.
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, merseine, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn merseine_keeps_the_creature_tapped_while_it_has_a_net_counter() {
    for nets in [0, 1] {
        let s = Scenario::new()
            .step(Step::End)
            .turn(2)
            .unknown_library(P1, 3)
            .battlefield_tapped(P1, &[GRIZZLY_BEARS])
            .attached(P0, &MERSEINE, P1, &GRIZZLY_BEARS)
            .counters(P0, &MERSEINE, CounterKind::Named("net".into()), nets)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep
        });
        assert_eq!(s.object(bears).unwrap().tapped, nets > 0);
    }
}

#[test]
fn merseine_enters_with_three_net_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MERSEINE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let s = resolve_top(&cast(&s, P0, &MERSEINE, vec![bears], Payment::from_pool()));
    let merseine = s.find_on_battlefield(P0, &MERSEINE).unwrap();
    let net = CounterKind::Named("net".into());
    assert_eq!(s.object(merseine).unwrap().counter(&net), 3);
}

#[test]
fn merseine_is_offered_to_the_creatures_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .battlefield(P0, &[FOREST, FOREST])
        .attached(P0, &MERSEINE, P1, &GRIZZLY_BEARS)
        .counters(P0, &MERSEINE, CounterKind::Named("net".into()), 2)
        .build();
    let m = s.find_on_battlefield(P0, &MERSEINE).unwrap();
    let i = ability_index(&s, m, "Remove a net counter");
    assert!(queries::can_activate(&s, P1, m, i));
    let s = act(&s, GameAction::pass(P1));
    assert!(!queries::can_activate(&s, P0, m, i));
}

/// High Tide: "Until end of turn, whenever a player taps an Island for mana, that
/// player adds an additional {U}." Rulings: any land with the type, also
/// one that enters after it resolved.
#[test]
fn high_tide_adds_mana_for_either_player() {
    let s = Scenario::new()
        .hand(P0, &[HIGH_TIDE, ISLAND])
        .battlefield(P1, &[STEAM_VENTS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &HIGH_TIDE, vec![], Payment::from_pool()));
    let s = play_land(&s, P0, &ISLAND);
    let tap = |s: &GameState, p, card: &OracleId, kind| {
        let id = s.find_on_battlefield(p, card).unwrap();
        activate_for_mana(s, p, id, 0, Payment::default(), kind).unwrap()
    };
    let mine = tap(&s, P0, &ISLAND, ManaType::Blue);
    assert_eq!(mine.player(P0).mana_pool.get(ManaType::Blue), 2);
    let s = act(&s, GameAction::pass(P0));
    let theirs = tap(&s, P1, &STEAM_VENTS, ManaType::Red);
    assert_eq!(theirs.player(P1).mana_pool.get(ManaType::Red), 1);
    assert_eq!(theirs.player(P1).mana_pool.get(ManaType::Blue), 1);
    let forest = tap(&s, P1, &FOREST, ManaType::Green);
    assert_eq!(forest.player(P1).mana_pool.total(), 1);
}

#[test]
fn tidal_flats_first_strike_for_blockers_unless_paid() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, SERRA_ANGEL, FOREST])
        .battlefield(P1, &[TIDAL_FLATS, GRIZZLY_BEARS, ISLAND, ISLAND])
        .build();
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[giant, bf(&s, P0, &SERRA_ANGEL)], P1));
    let s = act(&block(&s, P1, bears, giant), GameAction::pass(P0));
    let flats = bf(&s, P1, &TIDAL_FLATS);
    let i = ability_index(&s, flats, "without flying");
    let s = resolve_top(&activate(&s, P1, flats, i, vec![], Payment::tap(&islands)).unwrap());
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none());
    assert!(declined.has_keyword(bears, Keyword::FirstStrike));
    let paid = pay(&s, P0, Some(Payment::tap(&[bf(&s, P0, &FOREST)])));
    assert!(!paid.has_keyword(bears, Keyword::FirstStrike));
}

/// "Whenever there are four or more tide counters, remove all."
#[test]
fn homarid_follows_the_tide() {
    let tide = || CounterKind::Named("tide".into());
    for (before, after, power) in [(1, 2, 2), (2, 3, 3), (3, 0, 2), (0, 1, 1)] {
        let s = at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[HOMARID])
                .counters(P0, &HOMARID, tide(), before),
            P0,
        );
        let s = resolve_stack(&s);
        let homarid = bf(&s, P0, &HOMARID);
        assert_eq!(s.object(homarid).unwrap().counter(&tide()), after);
        assert_eq!(s.power(homarid), Some(power));
    }
}

#[test]
fn vodalian_war_machine_sinks_with_its_crew() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(
            P0,
            &[
                VODALIAN_WAR_MACHINE,
                MERFOLK_OF_THE_PEARL_TRIDENT,
                RIVER_MERFOLK,
            ],
        )
        .mana(P0, ManaType::Black, 3)
        .build();
    let machine = bf(&s, P0, &VODALIAN_WAR_MACHINE);
    let crew = bf(&s, P0, &MERFOLK_OF_THE_PEARL_TRIDENT);
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![crew])],
        ..Payment::default()
    };
    let i = ability_index(&s, machine, "+2/+1");
    let s = resolve_top(&activate(&s, P0, machine, i, vec![], payment).unwrap());
    assert_eq!((s.power(machine), s.toughness(machine)), (Some(2), Some(5)));
    let target = vec![Target::Object(machine)];
    let s = resolve_stack(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    assert!(s.object(crew).is_none());
    assert!(s.find_on_battlefield(P0, &RIVER_MERFOLK).is_some());
}
