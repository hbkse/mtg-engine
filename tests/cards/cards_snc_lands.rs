//! Streets of New Capenna, lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The five basics, one each, for a library to fetch from.
const BASICS: [OracleId; 5] = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];

/// The gain-lands: playing one sacrifices it; when you do, a basic of one of
/// its three types comes in tapped, you shuffle and gain 1 life.
#[test]
fn gain_lands_fetch_one_of_their_three_basics() {
    let lands: [(OracleId, [OracleId; 3]); 5] = [
        (BROKERS_HIDEOUT, [FOREST, PLAINS, ISLAND]),
        (CABARETTI_COURTYARD, [MOUNTAIN, FOREST, PLAINS]),
        (MAESTROS_THEATER, [ISLAND, SWAMP, MOUNTAIN]),
        (OBSCURA_STOREFRONT, [PLAINS, ISLAND, SWAMP]),
        (RIVETEERS_OVERLOOK, [SWAMP, MOUNTAIN, FOREST]),
    ];
    for (land, allowed) in lands {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .library(P0, &BASICS)
            .build();
        let s = play_land(&s, P0, &land);
        assert_eq!(s.stack.len(), 1, "the enters trigger");
        let s = resolve_top(&s);
        assert!(s.find_in_graveyard(P0, &land).is_some(), "sacrificed");
        assert_eq!(s.stack.len(), 1, "the reflexive trigger");
        let s = resolve_top(&s);
        assert!(s.pending.is_some(), "a search choice");
        // Only the three printed types can be chosen.
        for basic in BASICS.iter().filter(|b| !allowed.contains(b)) {
            let id = find_in_library(&s, P0, basic).unwrap();
            assert!(
                apply(
                    &s,
                    GameAction::ChooseObjects {
                        player: P0,
                        objects: vec![id],
                    },
                    &ApplyFlags::NONE
                )
                .is_err(),
                "{basic} isn't one of the three"
            );
        }
        let chosen = find_in_library(&s, P0, &allowed[1]).unwrap();
        let s = choose(&s, P0, vec![chosen]);
        let basic = s.find_on_battlefield(P0, &allowed[1]).unwrap();
        assert!(s.object(basic).unwrap().tapped, "enters tapped");
        assert_eq!(s.player(P0).life, 21);
    }
}

/// The tapped duals: enter tapped, tap for either color, and "{2}{A}{B}, {T},
/// Sacrifice this land: Draw a card."
#[test]
fn tapped_duals_make_two_colors_and_cycle_themselves() {
    let duals: [(OracleId, [ManaType; 2]); 5] = [
        (BOTANICAL_PLAZA, [ManaType::Green, ManaType::White]),
        (RACERS_RING, [ManaType::Red, ManaType::Green]),
        (SKYBRIDGE_TOWERS, [ManaType::White, ManaType::Blue]),
        (TRAMWAY_STATION, [ManaType::Black, ManaType::Red]),
        (WATERFRONT_DISTRICT, [ManaType::Blue, ManaType::Black]),
    ];
    for (land, colors) in duals {
        // Enters tapped.
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
        // Taps for each of its colors.
        for color in colors {
            let s = Scenario::new()
                .battlefield(P0, std::slice::from_ref(&land))
                .build();
            let id = s.find_on_battlefield(P0, &land).unwrap();
            let s = (0..4)
                .find_map(|i| activate_for_mana(&s, P0, id, i, Payment::default(), color).ok())
                .expect("a mana ability");
            assert_eq!(s.player(P0).mana_pool.get(color), 1);
        }
        // Sacrifice to draw: {2} plus its two colors.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .unknown_library(P0, 3)
            .mana(P0, colors[0], 1)
            .mana(P0, colors[1], 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let i = ability_index(&s, id, "Draw a card");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_in_graveyard(P0, &land).is_some());
        assert_eq!(s.player(P0).hand.len(), 1);
        // Two mana is short.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .unknown_library(P0, 3)
            .mana(P0, colors[0], 1)
            .mana(P0, colors[1], 1)
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let i = ability_index(&s, id, "Draw a card");
        assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
    }
}

/// The tri-lands: basic land types, enter tapped, tap for any of three
/// colors, cycling {3}.
#[test]
fn tri_lands_tap_for_three_colors_and_cycle() {
    let lands: [(OracleId, [&str; 3], [ManaType; 3]); 5] = [
        (
            JETMIRS_GARDEN,
            ["Mountain", "Forest", "Plains"],
            [ManaType::Red, ManaType::Green, ManaType::White],
        ),
        (
            RAFFINES_TOWER,
            ["Plains", "Island", "Swamp"],
            [ManaType::White, ManaType::Blue, ManaType::Black],
        ),
        (
            SPARAS_HEADQUARTERS,
            ["Forest", "Plains", "Island"],
            [ManaType::Green, ManaType::White, ManaType::Blue],
        ),
        (
            XANDERS_LOUNGE,
            ["Island", "Swamp", "Mountain"],
            [ManaType::Blue, ManaType::Black, ManaType::Red],
        ),
        (
            ZIATORAS_PROVING_GROUND,
            ["Swamp", "Mountain", "Forest"],
            [ManaType::Black, ManaType::Red, ManaType::Green],
        ),
    ];
    for (land, types, colors) in lands {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "enters tapped");
        for t in types {
            assert!(s.characteristics(id).unwrap().has_subtype(t));
        }
        for color in colors {
            let s = Scenario::new()
                .battlefield(P0, std::slice::from_ref(&land))
                .build();
            let id = s.find_on_battlefield(P0, &land).unwrap();
            let s = (0..4)
                .find_map(|i| activate_for_mana(&s, P0, id, i, Payment::default(), color).ok())
                .expect("a mana ability");
            assert_eq!(s.player(P0).mana_pool.get(color), 1);
        }
        // Cycling {3}: discard it from hand, draw a card.
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let card = s.find_in_hand(P0, &land).unwrap();
        let i = ability_index(&s, card, "cycling");
        let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_in_graveyard(P0, &land).is_some());
        assert_eq!(s.player(P0).hand.len(), 1);
    }
}
