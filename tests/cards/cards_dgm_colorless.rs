//! Behaviour tests for the colorless Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Each Cluestone: "{T}: Add {A} or {B}. {A}{B}, {T}, Sacrifice this
/// artifact: Draw a card."
#[test]
fn cluestones_tap_for_either_color_and_sacrifice_to_draw() {
    let stones = [
        (AZORIUS_CLUESTONE, ManaType::White, ManaType::Blue),
        (BOROS_CLUESTONE, ManaType::Red, ManaType::White),
        (DIMIR_CLUESTONE, ManaType::Blue, ManaType::Black),
        (GOLGARI_CLUESTONE, ManaType::Black, ManaType::Green),
        (GRUUL_CLUESTONE, ManaType::Red, ManaType::Green),
        (IZZET_CLUESTONE, ManaType::Blue, ManaType::Red),
        (ORZHOV_CLUESTONE, ManaType::White, ManaType::Black),
        (RAKDOS_CLUESTONE, ManaType::Black, ManaType::Red),
        (SELESNYA_CLUESTONE, ManaType::Green, ManaType::White),
        (SIMIC_CLUESTONE, ManaType::Green, ManaType::Blue),
    ];
    for (stone, a, b) in stones {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&stone))
            .build();
        let id = s.find_on_battlefield(P0, &stone).unwrap();
        let i = s
            .characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .position(|x| matches!(x, Ability::Activated(_)))
            .expect("the mana ability");
        for chosen in [a, b] {
            let after = activate_for_mana(&s, P0, id, i, Payment::from_pool(), chosen).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(chosen), 1);
        }
        // Draw: both colors, tap and sacrifice.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&stone))
            .unknown_library(P0, 5)
            .mana(P0, a, 1)
            .mana(P0, b, 1)
            .build();
        let id = s.find_on_battlefield(P0, &stone).unwrap();
        let i = ability_index(&s, id, "Draw a card");
        let hand = s.player(P0).hand.len();
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), hand + 1, "{stone}");
        assert!(s.find_on_battlefield(P0, &stone).is_none());
        // One mana of the two isn't enough.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&stone))
            .unknown_library(P0, 5)
            .mana(P0, a, 2)
            .build();
        let id = s.find_on_battlefield(P0, &stone).unwrap();
        let i = ability_index(&s, id, "Draw a card");
        assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
    }
}
