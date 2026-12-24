//! Strixhaven: School of Mages (STX): lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Snarls ----------------------------------------------------------------------------

/// A snarl, the basic lands it reveals, one land it doesn't, and the
/// colors it taps for.
fn snarls() -> Vec<(OracleId, [OracleId; 2], OracleId, [ManaType; 2])> {
    vec![
        (
            FROSTBOIL_SNARL,
            [ISLAND, MOUNTAIN],
            FOREST,
            [ManaType::Blue, ManaType::Red],
        ),
        (
            FURYCALM_SNARL,
            [MOUNTAIN, PLAINS],
            ISLAND,
            [ManaType::Red, ManaType::White],
        ),
        (
            NECROBLOSSOM_SNARL,
            [SWAMP, FOREST],
            PLAINS,
            [ManaType::Black, ManaType::Green],
        ),
        (
            SHINESHADOW_SNARL,
            [PLAINS, SWAMP],
            FOREST,
            [ManaType::White, ManaType::Black],
        ),
        (
            VINEGLIMMER_SNARL,
            [FOREST, ISLAND],
            SWAMP,
            [ManaType::Green, ManaType::Blue],
        ),
    ]
}

/// Each snarl: revealing either of its land types from the hand keeps it
/// untapped (and declining taps it); a matching land on the battlefield
/// doesn't count; it taps for either of its colors.
#[test]
fn snarls_reveal_a_land_type_or_enter_tapped() {
    for (snarl, types, other, colors) in snarls() {
        for t in &types {
            let s = Scenario::new()
                .hand(P0, &[snarl.clone(), t.clone()])
                .build();
            let s = play_land(&s, P0, &snarl);
            let land = enter_choice_for(&s, &snarl);
            assert!(!option(&s, P0, 1).object(land).unwrap().tapped);
            assert!(option(&s, P0, 0).object(land).unwrap().tapped);
        }
        let s = Scenario::new()
            .hand(P0, &[snarl.clone(), other.clone()])
            .battlefield(P0, &types)
            .build();
        let s = play_land(&s, P0, &snarl);
        assert!(s.pending.is_none(), "nothing to reveal");
        let land = s.find_on_battlefield(P0, &snarl).unwrap();
        assert!(s.object(land).unwrap().tapped);

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&snarl))
            .build();
        let land = s.find_on_battlefield(P0, &snarl).unwrap();
        for color in colors {
            let tapped = activate_for_mana(&s, P0, land, 1, Payment::default(), color).unwrap();
            assert_eq!(tapped.player(P0).mana_pool.get(color), 1);
        }
    }
}
