//! Behaviour tests for the Shadowmoor (SHM) lands: each test plays or
//! activates the land and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A filter land: "{T}: Add {C}. {A/B}, {T}: Add {A}{A}, {A}{B} or {B}{B}."
fn filter_land(land: OracleId, hybrid: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .mana(P0, hybrid[0], 1)
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    // {T}: Add {C}.
    let c = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // The filter ability turns one mana of either color into two.
    let combos = [
        vec![hybrid[0], hybrid[0]],
        vec![hybrid[0], hybrid[1]],
        vec![hybrid[1], hybrid[1]],
    ];
    for mana in combos {
        let r = apply(
            &s,
            GameAction::activate(P0, id, 1)
                .payment(Payment {
                    additional: vec![AdditionalCost::ManaCombination {
                        source: id,
                        ability: 1,
                        mana: mana.clone(),
                    }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        assert_eq!(r.player(P0).mana_pool.total(), 2, "{mana:?}");
        assert!(r.object(id).unwrap().tapped);
    }
    // Another color isn't allowed.
    let other = [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .find(|m| !hybrid.contains(m))
    .unwrap();
    assert!(
        apply(
            &s,
            GameAction::activate(P0, id, 1)
                .payment(Payment {
                    additional: vec![AdditionalCost::ManaCombination {
                        source: id,
                        ability: 1,
                        mana: vec![other, other],
                    }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    // Without a mana of its colors to pay {A/B} it can't be used.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    assert!(
        apply(
            &s,
            GameAction::activate(P0, id, 1)
                .payment(Payment {
                    additional: vec![AdditionalCost::ManaCombination {
                        source: id,
                        ability: 1,
                        mana: vec![hybrid[0], hybrid[0]],
                    }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn fire_lit_thicket_filters_red_and_green() {
    filter_land(FIRE_LIT_THICKET, [ManaType::Red, ManaType::Green]);
}

#[test]
fn graven_cairns_filters_black_and_red() {
    filter_land(GRAVEN_CAIRNS, [ManaType::Black, ManaType::Red]);
}

#[test]
fn mystic_gate_filters_white_and_blue() {
    filter_land(MYSTIC_GATE, [ManaType::White, ManaType::Blue]);
}

#[test]
fn sunken_ruins_filters_blue_and_black() {
    filter_land(SUNKEN_RUINS, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn wooded_bastion_filters_green_and_white() {
    filter_land(WOODED_BASTION, [ManaType::Green, ManaType::White]);
}

/// Reflecting Pool: "{T}: Add one mana of any type that a land you control
/// could produce."
#[test]
fn reflecting_pool_copies_what_other_lands_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[REFLECTING_POOL, FOREST, MOUNTAIN])
        .build();
    let pool = s.find_on_battlefield(P0, &REFLECTING_POOL).unwrap();
    let r = activate_for_mana(&s, P0, pool, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(r.player(P0).mana_pool.get(ManaType::Red), 1);
    let g = activate_for_mana(&s, P0, pool, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(g.player(P0).mana_pool.get(ManaType::Green), 1);
    let u = activate_for_mana(&s, P0, pool, 0, Payment::default(), ManaType::Blue);
    assert!(
        u.is_err() || u.unwrap().player(P0).mana_pool.get(ManaType::Blue) == 0,
        "no land could make {{U}}"
    );
}

#[test]
fn reflecting_pool_includes_colorless_and_ignores_opponents_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[REFLECTING_POOL, MYSTIC_GATE])
        .battlefield(P1, &[FOREST])
        .build();
    let pool = s.find_on_battlefield(P0, &REFLECTING_POOL).unwrap();
    let c = activate_for_mana(&s, P0, pool, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let w = activate_for_mana(&s, P0, pool, 0, Payment::default(), ManaType::White).unwrap();
    assert_eq!(
        w.player(P0).mana_pool.get(ManaType::White),
        1,
        "Mystic Gate's {{W}}"
    );
    let g = activate_for_mana(&s, P0, pool, 0, Payment::default(), ManaType::Green);
    assert!(
        g.is_err() || g.unwrap().player(P0).mana_pool.get(ManaType::Green) == 0,
        "an opponent's Forest doesn't count"
    );
}

/// The Leechridden Swamp cycle: basic land type, enters tapped, and a second
/// ability only with two or more permanents of the color.
fn cycle_land(
    land: OracleId,
    color: ManaType,
    colored_creature: OracleId,
    other: OracleId,
    extra: impl Fn(Scenario) -> Scenario,
) -> (GameState, ObjectId) {
    // Enters tapped.
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&land))
        .build();
    let s = play_land(&s, P0, &land);
    let id = s.find_on_battlefield(P0, &land).unwrap();
    assert!(s.object(id).unwrap().tapped, "enters tapped");
    // Taps for its color.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let m = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(m.player(P0).mana_pool.get(color), 1);
    // Two permanents of its color: the ability works; one: it doesn't.
    let two = extra(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .battlefield(P0, &[colored_creature.clone(), colored_creature.clone()])
            .mana(P0, color, 1),
    )
    .build();
    let one = extra(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .battlefield(P0, &[colored_creature, other])
            .mana(P0, color, 1),
    )
    .build();
    let id_one = one.find_on_battlefield(P0, &land).unwrap();
    let i = one
        .abilities_of(id_one)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if !x.mana_ability))
        .unwrap();
    assert!(activate(&one, P0, id_one, i, vec![], Payment::from_pool()).is_err());
    let id_two = two.find_on_battlefield(P0, &land).unwrap();
    (two, id_two)
}

fn second_ability(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if !x.mana_ability))
        .unwrap()
}

#[test]
fn leechridden_swamp_drains_with_two_black_permanents() {
    let (s, id) = cycle_land(
        LEECHRIDDEN_SWAMP,
        ManaType::Black,
        WALKING_CORPSE,
        GRIZZLY_BEARS,
        |s| s,
    );
    let i = second_ability(&s, id);
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn madblind_mountain_shuffles_with_two_red_permanents() {
    let (s, id) = cycle_land(
        MADBLIND_MOUNTAIN,
        ManaType::Red,
        HILL_GIANT,
        GRIZZLY_BEARS,
        |s| s.library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS]),
    );
    let i = second_ability(&s, id);
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).library.len(), 5);
    assert!(s.pending.is_none());
}

#[test]
fn mistveil_plains_bottoms_a_graveyard_card_with_two_white_permanents() {
    let (s, id) = cycle_land(
        MISTVEIL_PLAINS,
        ManaType::White,
        ELITE_VANGUARD,
        GRIZZLY_BEARS,
        |s| {
            s.graveyard(P0, &[SHIVAN_DRAGON])
                .graveyard(P1, &[SHOCK])
                .library(P0, &[FOREST, ISLAND])
        },
    );
    let i = second_ability(&s, id);
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "your graveyard only"
    );
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(dragon)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).library.len(), 3);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id,
        Some(SHIVAN_DRAGON)
    );
}

#[test]
fn moonring_island_looks_with_two_blue_permanents() {
    let (s, id) = cycle_land(
        MOONRING_ISLAND,
        ManaType::Blue,
        AIR_ELEMENTAL,
        GRIZZLY_BEARS,
        |s| s.library(P1, &[SHIVAN_DRAGON, FOREST]),
    );
    let i = second_ability(&s, id);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2, "looking moves nothing");
}

#[test]
fn sapseep_forest_gains_life_with_two_green_permanents() {
    let (s, id) = cycle_land(
        SAPSEEP_FOREST,
        ManaType::Green,
        GRIZZLY_BEARS,
        HILL_GIANT,
        |s| s,
    );
    let i = second_ability(&s, id);
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}
