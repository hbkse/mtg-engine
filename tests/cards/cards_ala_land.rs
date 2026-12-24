//! Behaviour tests for the Shards of Alara (ALA) lands: the five tri-lands
//! and the five Panoramas.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The three-colour lands enter tapped and tap for exactly their colours.
#[test]
fn tri_lands_enter_tapped_and_make_three_colors() {
    let lands = [
        (
            ARCANE_SANCTUM,
            [ManaType::White, ManaType::Blue, ManaType::Black],
        ),
        (
            CRUMBLING_NECROPOLIS,
            [ManaType::Blue, ManaType::Black, ManaType::Red],
        ),
        (
            JUNGLE_SHRINE,
            [ManaType::Red, ManaType::Green, ManaType::White],
        ),
        (
            SAVAGE_LANDS,
            [ManaType::Black, ManaType::Red, ManaType::Green],
        ),
        (
            SEASIDE_CITADEL,
            [ManaType::Green, ManaType::White, ManaType::Blue],
        ),
    ];
    for (land, colors) in lands {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let t = play_land(&s, P0, &land);
        let id = t.find_on_battlefield(P0, &land).unwrap();
        assert!(t.object(id).unwrap().tapped, "{land} enters tapped");
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let i = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        for c in colors {
            let t = activate_for_mana(&s, P0, id, i, Payment::default(), c)
                .unwrap_or_else(|e| panic!("{land} {c:?}: {e}"));
            assert_eq!(t.player(P0).mana_pool.total(), 1);
        }
        assert!(activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Colorless).is_err());
        let off = ANY_OTHER.into_iter().find(|c| !colors.contains(c)).unwrap();
        assert!(activate_for_mana(&s, P0, id, i, Payment::default(), off).is_err());
    }
}

const ANY_OTHER: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

/// Each Panorama taps for {C}; {1}, {T}, sacrifice: fetch a basic land of
/// one of its three types, tapped (not a fourth type), then shuffle.
#[test]
fn panoramas_fetch_their_three_basic_types() {
    let panoramas = [
        (BANT_PANORAMA, ["Forest", "Plains", "Island"], "Swamp"),
        (ESPER_PANORAMA, ["Plains", "Island", "Swamp"], "Forest"),
        (GRIXIS_PANORAMA, ["Island", "Swamp", "Mountain"], "Plains"),
        (JUND_PANORAMA, ["Swamp", "Mountain", "Forest"], "Island"),
        (NAYA_PANORAMA, ["Mountain", "Forest", "Plains"], "Swamp"),
    ];
    let basic = |n: &str| match n {
        "Forest" => FOREST,
        "Plains" => PLAINS,
        "Island" => ISLAND,
        "Swamp" => SWAMP,
        _ => MOUNTAIN,
    };
    for (card, types, other) in panoramas {
        let setup = || {
            Scenario::new()
                .battlefield(P0, std::slice::from_ref(&card))
                .library(
                    P0,
                    &[FOREST, PLAINS, ISLAND, SWAMP, MOUNTAIN, GRIZZLY_BEARS],
                )
                .mana(P0, ManaType::Colorless, 1)
                .build()
        };
        let s = setup();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        let tap = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let t = activate_for_mana(&s, P0, id, tap, Payment::default(), ManaType::Colorless)
            .unwrap_or_else(|e| panic!("{card}: {e}"));
        assert_eq!(t.player(P0).mana_pool.total(), 1 + 1);
        let fetch = ability_index(&s, id, "Search your library");
        let t = resolve_top(&activate(&s, P0, id, fetch, vec![], Payment::from_pool()).unwrap());
        assert!(t.find_on_battlefield(P0, &card).is_none());
        // The sacrificed land is in the graveyard; the search offers only
        // the three types.
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = t.pending.clone()
        else {
            panic!("{card}: expected the search, got {:?}", t.pending);
        };
        let names: Vec<String> = candidates
            .iter()
            .map(|c| t.object(*c).unwrap().card.name.clone())
            .collect();
        assert_eq!(names.len(), 3, "{card}: {names:?}");
        assert!(!names.iter().any(|n| n == other), "{card}: {names:?}");
        for ty in types {
            assert!(names.iter().any(|n| n == ty), "{card} offers {ty}");
        }
        let pick = candidates[0];
        let kind = t.object(pick).unwrap().card.name.clone();
        let t = choose(&t, P0, vec![pick]);
        let fetched = t.find_on_battlefield(P0, &basic(&kind)).unwrap();
        assert!(t.object(fetched).unwrap().tapped);
        assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    }
}

/// A Panorama needs {1} to fetch (the tap is a separate cost).
#[test]
fn panorama_needs_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NAYA_PANORAMA])
        .library(P0, &[FOREST])
        .build();
    let id = s.find_on_battlefield(P0, &NAYA_PANORAMA).unwrap();
    let fetch = ability_index(&s, id, "Search your library");
    assert!(activate(&s, P0, id, fetch, vec![], Payment::from_pool()).is_err());
}
