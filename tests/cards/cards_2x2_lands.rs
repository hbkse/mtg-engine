//! Behaviour tests for the land cards of Double Masters 2022 (2X2): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cryptic Spires: "As you create your deck, circle two of the colors below.
/// This land enters tapped. {T}: Add one mana of either of the circled
/// colors." The deck says which on each copy; a copy of it has the same.
#[test]
fn cryptic_spires_makes_the_colors_circled_on_it() {
    let circled = OracleId::new(format!("{}+WB", CRYPTIC_SPIRES.as_str()));
    let s = Scenario::new()
        .hand(P0, &[circled.clone(), VESUVA])
        .battlefield(P0, &[circled, CRYPTIC_SPIRES])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let made = |s: &GameState, land: ObjectId| -> Vec<ManaType> {
        ManaType::ALL
            .into_iter()
            .filter(|m| {
                activate_for_mana(s, P0, land, 1, Payment::default(), *m)
                    .is_ok_and(|s| s.player(P0).mana_pool.total() == 1)
            })
            .collect()
    };
    let there = s.find_all_on_battlefield(P0, &CRYPTIC_SPIRES);
    assert_eq!(made(&s, there[0]), [ManaType::White, ManaType::Black]);
    assert_eq!(made(&s, there[1]), [], "none are circled on this one");
    let played = play_land(&s, P0, &CRYPTIC_SPIRES);
    assert!(
        played
            .object(*played.battlefield.last().unwrap())
            .unwrap()
            .tapped
    );
    let s = play_land(&s, P0, &VESUVA);
    let s = choose(&s, P0, vec![there[0]]);
    let copy = *s.battlefield.last().unwrap();
    assert!(s.object(copy).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number > 1 && s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(made(&s, copy), [ManaType::White, ManaType::Black]);
}
