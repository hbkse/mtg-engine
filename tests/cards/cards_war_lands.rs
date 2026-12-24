//! War of the Spark (WAR): lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Emergence Zone --------------------------------------------------------------------

/// Emergence Zone: {1}, {T}, sacrifice: cast spells this turn as though they had flash.
#[test]
fn emergence_zone_gives_flash_for_the_turn() {
    let build = || {
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
            .battlefield(P0, &[EMERGENCE_ZONE])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = build();
    let zone = s.find_on_battlefield(P0, &EMERGENCE_ZONE).unwrap();
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // A creature spell with a spell on the stack needs flash.
    assert!(try_cast(&t, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    let i = ability_index(&s, zone, "flash");
    let s = settle(&activate(&s, P0, zone, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &EMERGENCE_ZONE).is_none());
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(try_cast(&t, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

// ----- Gateway Plaza ---------------------------------------------------------------------

/// Gateway Plaza: enters tapped, and is sacrificed unless you pay {1}.
#[test]
fn gateway_plaza_is_sacrificed_unless_you_pay() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GATEWAY_PLAZA])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = play_land(&build(), P0, &GATEWAY_PLAZA);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let plaza = s.find_on_battlefield(P0, &GATEWAY_PLAZA).unwrap();
    assert!(s.object(plaza).unwrap().tapped);

    let s = play_land(&build(), P0, &GATEWAY_PLAZA);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &GATEWAY_PLAZA).is_none());
}

/// Gateway Plaza taps for one mana of any color.
#[test]
fn gateway_plaza_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[GATEWAY_PLAZA]).build();
    let plaza = s.find_on_battlefield(P0, &GATEWAY_PLAZA).unwrap();
    let t = (0..4)
        .find_map(|i| activate_for_mana(&s, P0, plaza, i, Payment::default(), ManaType::Blue).ok())
        .unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- Karn's Bastion --------------------------------------------------------------------

/// Karn's Bastion: {4}, {T}: proliferate.
#[test]
fn karns_bastion_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[KARNS_BASTION, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bastion = s.find_on_battlefield(P0, &KARNS_BASTION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, bastion, "Proliferate");
    let s = resolve_top(&activate(&s, P0, bastion, i, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

// ----- Mobilized District ----------------------------------------------------------------

/// Mobilized District: {4} makes it a 3/3 vigilant Citizen creature land until end of turn.
#[test]
fn mobilized_district_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOBILIZED_DISTRICT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let district = s.find_on_battlefield(P0, &MOBILIZED_DISTRICT).unwrap();
    let i = ability_index(&s, district, "3/3 Citizen");
    let s = settle(&activate(&s, P0, district, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.is_creature(district));
    assert_eq!(
        (s.power(district), s.toughness(district)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(district, Keyword::Vigilance));
    assert!(
        s.characteristics(district)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
}

/// Mobilized District costs {1} less for each legendary creature and planeswalker you control.
#[test]
fn mobilized_district_costs_less_with_legends() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MOBILIZED_DISTRICT,
                TEYO_THE_SHIELDMAGE,
                GOD_ETERNAL_OKETRA,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let district = s.find_on_battlefield(P0, &MOBILIZED_DISTRICT).unwrap();
    let i = ability_index(&s, district, "3/3 Citizen");
    // Two legends: {4} costs {2}.
    let s = settle(&activate(&s, P0, district, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.is_creature(district));

    let s = Scenario::new()
        .battlefield(P0, &[MOBILIZED_DISTRICT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let district = s.find_on_battlefield(P0, &MOBILIZED_DISTRICT).unwrap();
    assert!(activate(&s, P0, district, i, vec![], Payment::from_pool()).is_err());
}

/// Interplanar Beacon: casting a planeswalker spell gains 1 life; its two
/// mana of different colors pay for planeswalker spells only.
#[test]
fn interplanar_beacon_pays_for_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[INTERPLANAR_BEACON, PLAINS, PLAINS, PLAINS, FOREST])
        .hand(P0, &[AJANI_THE_GREATHEARTED, HEALING_SALVE])
        .build();
    let ajani = s.find_in_hand(P0, &AJANI_THE_GREATHEARTED).unwrap();
    let action = queries::auto_payment(&s, &GameAction::cast(P0, ajani).build()).unwrap();
    let s2 = act(&s, action);
    assert_eq!(resolve_top(&s2).player(P0).life, 21);
    // Its colored mana can't pay for another kind of spell.
    let beacon = s.find_on_battlefield(P0, &INTERPLANAR_BEACON).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, beacon, 2, vec![], Payment::from_pool()).unwrap();
    let s = option(&option(&s, P0, 0), P0, 0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    let salve = s.find_in_hand(P0, &HEALING_SALVE).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            salve,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}
