//! Dominaria (DOM): lands.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;

use mtg_engine::*;

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// A check land enters tapped unless you control one of its two basic land
/// types (any land with the type counts, basic or not).
#[test]
fn check_lands_enter_tapped_unless_you_control_the_right_type() {
    let cases: [(OracleId, &str, OracleId, OracleId, &str); 5] = [
        (CLIFFTOP_RETREAT, "Mountain", MOUNTAIN, PLAINS, "Plains"),
        (HINTERLAND_HARBOR, "Forest", FOREST, ISLAND, "Island"),
        (ISOLATED_CHAPEL, "Plains", PLAINS, SWAMP, "Swamp"),
        (SULFUR_FALLS, "Island", ISLAND, MOUNTAIN, "Mountain"),
        (WOODLAND_CEMETERY, "Swamp", SWAMP, FOREST, "Forest"),
    ];
    for (check, _a, first, second, _b) in cases {
        for (helper, expect_tapped) in [
            (Some(first.clone()), false),
            (Some(second.clone()), false),
            (None, true),
        ] {
            let mut sc = Scenario::new().hand(P0, std::slice::from_ref(&check));
            if let Some(h) = &helper {
                sc = sc.battlefield(P0, std::slice::from_ref(h));
            }
            let s = sc.build();
            let s = play_land(&s, P0, &check);
            let land = s.find_on_battlefield(P0, &check).unwrap();
            assert_eq!(tapped(&s, land), expect_tapped, "{check:?} with {helper:?}");
        }
    }
}

/// Only lands you control count, and a nonbasic land with the type does.
#[test]
fn check_land_counts_your_nonbasic_typed_land_but_not_theirs() {
    let s = Scenario::new()
        .hand(P0, &[CLIFFTOP_RETREAT])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &CLIFFTOP_RETREAT);
    let land = s.find_on_battlefield(P0, &CLIFFTOP_RETREAT).unwrap();
    assert!(tapped(&s, land), "their Mountain doesn't count");
    // Stomping Ground is a Mountain Forest.
    let s = Scenario::new()
        .hand(P0, &[CLIFFTOP_RETREAT])
        .battlefield(P0, &[STOMPING_GROUND])
        .build();
    let s = play_land(&s, P0, &CLIFFTOP_RETREAT);
    let land = s.find_on_battlefield(P0, &CLIFFTOP_RETREAT).unwrap();
    assert!(!tapped(&s, land));
}

/// A check land taps for either of its colours.
#[test]
fn check_land_taps_for_either_colour() {
    let s = Scenario::new().battlefield(P0, &[SULFUR_FALLS]).build();
    let land = s.find_on_battlefield(P0, &SULFUR_FALLS).unwrap();
    for color in [ManaType::Blue, ManaType::Red] {
        let after =
            activate_for_mana(&s, P0, land, 0, Payment::default(), color).unwrap_or_else(|_| {
                activate_for_mana(&s, P0, land, 1, Payment::default(), color).unwrap()
            });
        assert_eq!(after.player(P0).mana_pool.total(), 1);
    }
}

fn memorial_position(land: OracleId) -> GameState {
    Scenario::new().hand(P0, &[land]).build()
}

/// Every Memorial enters tapped.
#[test]
fn memorials_enter_tapped() {
    for m in [
        MEMORIAL_TO_FOLLY,
        MEMORIAL_TO_GENIUS,
        MEMORIAL_TO_GLORY,
        MEMORIAL_TO_UNITY,
        MEMORIAL_TO_WAR,
    ] {
        let s = play_land(&memorial_position(m.clone()), P0, &m);
        let land = s.find_on_battlefield(P0, &m).unwrap();
        assert!(tapped(&s, land), "{m:?}");
    }
}

/// Memorial to Folly: returns a creature card from your graveyard, and only
/// a creature card.
#[test]
fn memorial_to_folly_returns_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORIAL_TO_FOLLY])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s.find_on_battlefield(P0, &MEMORIAL_TO_FOLLY).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let idx = ability_index(&s, me, "Return target creature card");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &MEMORIAL_TO_FOLLY).is_none());
}

/// Memorial to Genius: sacrifice to draw two.
#[test]
fn memorial_to_genius_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORIAL_TO_GENIUS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .build();
    let me = s.find_on_battlefield(P0, &MEMORIAL_TO_GENIUS).unwrap();
    let idx = ability_index(&s, me, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P0, &MEMORIAL_TO_GENIUS).is_none());
}

/// Memorial to Glory: two Soldiers.
#[test]
fn memorial_to_glory_makes_two_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORIAL_TO_GLORY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let me = s.find_on_battlefield(P0, &MEMORIAL_TO_GLORY).unwrap();
    let idx = ability_index(&s, me, "Soldier");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let soldiers = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(token_ids::SOLDIER_1_1_WHITE))
        .count();
    assert_eq!(soldiers, 2);
}

/// Memorial to Unity: a creature from the top five to hand, the rest on the
/// bottom.
#[test]
fn memorial_to_unity_digs_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORIAL_TO_UNITY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(
            P0,
            &[
                FOREST,
                ISLAND,
                GRIZZLY_BEARS,
                PLAINS,
                MOUNTAIN,
                SWAMP,
                SERRA_ANGEL,
            ],
        )
        .build();
    let me = s.find_on_battlefield(P0, &MEMORIAL_TO_UNITY).unwrap();
    let idx = ability_index(&s, me, "Look at the top five");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let bears = s.player(P0).library[2];
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    // The Swamp and the Angel were below the top five: now on top.
    let names: Vec<String> = s.player(P0).library[..2]
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, vec!["Swamp".to_string(), "Serra Angel".to_string()]);
}

/// Memorial to War: destroys a land.
#[test]
fn memorial_to_war_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORIAL_TO_WAR])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let me = s.find_on_battlefield(P0, &MEMORIAL_TO_WAR).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "Destroy target land");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

/// Cabal Stronghold: {C}, or {B} for each basic Swamp you control (a
/// nonbasic Swamp and their Swamps don't count).
#[test]
fn cabal_stronghold_counts_basic_swamps_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[CABAL_STRONGHOLD, SWAMP, SWAMP, BLOOD_CRYPT])
        .battlefield(P1, &[SWAMP])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let me = s.find_on_battlefield(P0, &CABAL_STRONGHOLD).unwrap();
    let colourless =
        activate_for_mana(&s, P0, me, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(colourless.player(P0).mana_pool.total(), 4);
    let idx = ability_index_by_mana(&s, me, 1);
    let black = activate_for_mana(&s, P0, me, idx, Payment::from_pool(), ManaType::Black).unwrap();
    assert_eq!(black.player(P0).mana_pool.get(ManaType::Black), 2);
}

fn ability_index_by_mana(_s: &GameState, _id: ObjectId, n: usize) -> usize {
    n
}

/// Zhalfirin Void: scries 1 as it enters.
#[test]
fn zhalfirin_void_scries_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[ZHALFIRIN_VOID])
        .unknown_library(P0, 5)
        .build();
    let s = play_land(&s, P0, &ZHALFIRIN_VOID);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}
