//! Station (rule 702.184) and station cards (rule 722).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

/// An ad-hoc station card: "Station. 3+ | Flying [2/3]".
fn test_skiff() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-skiff"), "Test Skiff", "{2}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(2, 3)
        .with_ability(Ability::station())
        .station_symbol(3, vec![Ability::Keyword(Keyword::Flying)], true)
}

fn station_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| *a == Ability::station())
        .expect("a station ability")
}

fn tap(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    }
}

fn position() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .permanent(P0, test_skiff())
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let skiff = s.find_on_battlefield_named(P0, "Test Skiff").unwrap();
    (s, skiff)
}

/// Rules 702.184a-b / 722.2b-c: tapping another creature puts charge
/// counters equal to its power on the station card; with N or more, it's
/// a creature with the striation's abilities and base power and toughness,
/// and before that it has no power or toughness.
#[test]
fn station_charges_and_the_station_symbol_turns_it_on() {
    let (s, skiff) = position();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!s.is_creature(skiff));
    assert_eq!(s.characteristics(skiff).unwrap().power, None, "722.2c");
    assert!(!s.has_keyword(skiff, Keyword::Flying));
    let i = station_index(&s, skiff);
    let s = activate(&s, P0, skiff, i, vec![], tap(vec![angel])).unwrap();
    assert!(s.object(angel).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 4);
    assert!(s.is_creature(skiff));
    assert!(s.has_keyword(skiff, Keyword::Flying));
    assert_eq!((s.power(skiff), s.toughness(skiff)), (Some(2), Some(3)));
}

/// Below N, the striation does nothing (722.2a); counters add up across
/// activations.
#[test]
fn station_below_the_threshold() {
    let (s, skiff) = position();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = station_index(&s, skiff);
    let s = resolve_top(&activate(&s, P0, skiff, i, vec![], tap(vec![bear])).unwrap());
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 2);
    assert!(!s.is_creature(skiff));
    assert!(!s.has_keyword(skiff, Keyword::Flying));
}

/// Rule 702.184a: "another" creature, and only as a sorcery.
#[test]
fn station_taps_another_creature_at_sorcery_speed() {
    let s = Scenario::new()
        .permanent(P0, test_skiff())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let skiff = s.find_on_battlefield_named(P0, "Test Skiff").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = station_index(&s, skiff);
    assert!(activate(&s, P0, skiff, i, vec![], tap(vec![skiff])).is_err());
    assert!(activate(&s, P0, skiff, i, vec![], Payment::from_pool()).is_err());
    let upkeep = Scenario::new()
        .step(Step::Upkeep)
        .permanent(P0, test_skiff())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let skiff = upkeep.find_on_battlefield_named(P0, "Test Skiff").unwrap();
    let err = activate(&upkeep, P0, skiff, i, vec![], tap(vec![bear])).unwrap_err();
    assert!(matches!(err, InvalidAction::SorceryTiming), "{err}");
}

/// Rule 608.2h: the tapped creature's power as it last existed, if it's
/// gone by the time the ability resolves.
#[test]
fn station_uses_last_known_power() {
    let s = Scenario::new()
        .permanent(P0, test_skiff())
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let skiff = s.find_on_battlefield_named(P0, "Test Skiff").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = station_index(&s, skiff);
    let s = activate(&s, P0, skiff, i, vec![], tap(vec![bear])).unwrap();
    // In response, the Bear Cub is killed.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 2);
}

/// Rule 702.184c: a static ability can make a creature station with its
/// toughness.
#[test]
fn station_using_toughness() {
    let warden = CardDefinition::enchantment(OracleId::new("test-warden"), "Warden", "{G}")
        .with_ability(Ability::Static(StaticAbility::stations_using_toughness(
            ObjectFilter::creature().you_control(),
        )));
    let s = Scenario::new()
        .permanent(P0, test_skiff())
        .permanent(P0, warden)
        .permanent(
            P0,
            CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{1}", &["Wall"], 1, 4),
        )
        .build();
    let skiff = s.find_on_battlefield_named(P0, "Test Skiff").unwrap();
    let wall = s.find_on_battlefield_named(P0, "Wall").unwrap();
    let i = station_index(&s, skiff);
    let s = resolve_top(&activate(&s, P0, skiff, i, vec![], tap(vec![wall])).unwrap());
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 4);
}

/// Rules 702.184c / 608.2h: a creature tapped for station that is gone by
/// the time the ability resolves is judged as it last existed: its
/// toughness was greater than its power, so a static saying such creatures
/// station using toughness still applies (Tapestry Warden's ruling).
#[test]
fn station_using_toughness_of_a_creature_that_left() {
    let warden = CardDefinition::enchantment(OracleId::new("test-warden"), "Warden", "{G}")
        .with_ability(Ability::Static(StaticAbility::stations_using_toughness(
            ObjectFilter::creature()
                .you_control()
                .toughness_above_power(),
        )));
    let s = Scenario::new()
        .permanent(P0, test_skiff())
        .permanent(P0, warden)
        .permanent(
            P0,
            CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{1}", &["Wall"], 0, 3),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let skiff = s.find_on_battlefield_named(P0, "Test Skiff").unwrap();
    let wall = s.find_on_battlefield_named(P0, "Wall").unwrap();
    let i = station_index(&s, skiff);
    let s = activate(&s, P0, skiff, i, vec![], tap(vec![wall])).unwrap();
    // In response, the Wall is killed.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Wall").is_none());
    let s = resolve_top(&s);
    assert_eq!(s.object(skiff).unwrap().counter(&charge()), 3);
}

/// Rules 609.4a / 702.184c: "stations Spacecraft and crews Vehicles as though
/// its power were tripled": what it counts for is three times its power, and
/// two such effects multiply; it saddles with its real power.
#[test]
fn station_and_crew_as_though_power_were_tripled() {
    let helmsman = |abilities: usize| {
        let mut card =
            CardDefinition::creature(OracleId::new("test-helmsman"), "Helmsman", "{1}", &[], 2, 2);
        for _ in 0..abilities {
            card = card.with_ability(Ability::Static(
                StaticAbility::stations_and_crews_as_though_power_multiplied(
                    ObjectFilter::attached_self(),
                    3,
                ),
            ));
        }
        card
    };
    let vehicle = |n| {
        CardDefinition::artifact(OracleId::new("test-wagon"), "Wagon", "{2}")
            .with_subtypes(&["Vehicle"])
            .with_pt(3, 3)
            .with_ability(Ability::crew(n))
    };
    for (abilities, counts) in [(1, 6), (2, 18)] {
        let s = Scenario::new()
            .permanent(P0, test_skiff())
            .permanent(P0, helmsman(abilities))
            .build();
        let skiff = s.find_on_battlefield_named(P0, "Test Skiff").unwrap();
        let tapped = tap(vec![s.find_on_battlefield_named(P0, "Helmsman").unwrap()]);
        let i = station_index(&s, skiff);
        let s = resolve_top(&activate(&s, P0, skiff, i, vec![], tapped).unwrap());
        assert_eq!(s.object(skiff).unwrap().counter(&charge()), counts);
    }
    for (crew, able) in [(6, true), (7, false)] {
        let s = Scenario::new()
            .permanent(P0, vehicle(crew))
            .permanent(P0, helmsman(1))
            .build();
        let wagon = s.find_on_battlefield_named(P0, "Wagon").unwrap();
        let helmsman = s.find_on_battlefield_named(P0, "Helmsman").unwrap();
        let crewed = activate(&s, P0, wagon, 0, vec![], tap(vec![helmsman]));
        assert_eq!(crewed.is_ok(), able, "crew {crew}");
        assert_eq!(
            mtg_engine::mechanics::crew::counts_for(&s, helmsman, TapCost::Saddle),
            2
        );
    }
}
