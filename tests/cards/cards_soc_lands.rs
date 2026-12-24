//! Behaviour tests for the Secrets of Strixhaven Commander (SOC) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The colors the land in play taps for (its two basic land types').
fn assert_taps_for(land: &OracleId, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .build();
    let id = bf(&s, P0, land);
    let c = s.characteristics(id).unwrap();
    for (color, subtype) in [
        (ManaType::White, "Plains"),
        (ManaType::Blue, "Island"),
        (ManaType::Black, "Swamp"),
        (ManaType::Red, "Mountain"),
        (ManaType::Green, "Forest"),
    ] {
        assert_eq!(c.has_subtype(subtype), colors.contains(&color), "{subtype}");
    }
    let mut made: Vec<ManaType> = queries::mana_sources(&s, P0)
        .iter()
        .flat_map(|o| o.produces.iter().chain(&o.options).copied())
        .collect();
    made.sort();
    let mut want = colors.to_vec();
    want.sort();
    assert_eq!(made, want);
}

fn plays(land: &OracleId, mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(land))
        .battlefield(P0, mine)
        .battlefield(P1, theirs)
        .build();
    play_land(&s, P0, land)
}

fn tapped(s: &GameState, land: &OracleId) -> bool {
    s.object(bf(s, P0, land)).unwrap().tapped
}

/// Turbulent Fen, Moor, Springs, Steppe and Wilderness: untapped only while
/// the opponent (not you) controls eight or more lands.
#[test]
fn turbulent_lands_need_eight_lands_of_the_opponents() {
    use ManaType::*;
    let eight = vec![FOREST; 8];
    for (land, colors) in [
        (TURBULENT_FEN, [Black, Green]),
        (TURBULENT_MOOR, [White, Black]),
        (TURBULENT_SPRINGS, [Blue, Red]),
        (TURBULENT_STEPPE, [Red, White]),
        (TURBULENT_WILDERNESS, [Green, Blue]),
    ] {
        assert!(tapped(&plays(&land, &[], &[]), &land));
        assert!(tapped(&plays(&land, &eight, &eight[..7]), &land));
        let s = plays(&land, &[], &eight);
        assert!(!tapped(&s, &land));
        assert_taps_for(&land, colors);
    }
}

/// Eclipsed Steppe and Scorched Geyser: untapped with two basic lands of
/// yours; nonbasic ones, or the opponent's, don't count.
#[test]
fn eclipsed_steppe_and_scorched_geyser_need_two_basic_lands() {
    for (land, colors) in [
        (ECLIPSED_STEPPE, [ManaType::White, ManaType::Black]),
        (SCORCHED_GEYSER, [ManaType::Blue, ManaType::Red]),
    ] {
        assert!(tapped(
            &plays(&land, &[FOREST, COASTAL_PEAK], &[FOREST, FOREST]),
            &land
        ));
        let s = plays(&land, &[FOREST, FOREST], &[]);
        assert!(!tapped(&s, &land));
        assert_taps_for(&land, colors);
    }
}

#[test]
fn coastal_peak_and_umbral_expanse_enter_tapped_or_cycle() {
    for (land, colors) in [
        (COASTAL_PEAK, [ManaType::Blue, ManaType::Red]),
        (UMBRAL_EXPANSE, [ManaType::White, ManaType::Black]),
    ] {
        let s = plays(&land, &[FOREST, FOREST], &[]);
        assert!(tapped(&s, &land));
        assert_taps_for(&land, colors);

        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cycle(&s, P0, &land));
        assert!(s.find_in_graveyard(P0, &land).is_some());
        assert!(s.find_in_hand(P0, &ISLAND).is_some());
    }
}
