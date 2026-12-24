//! Edge of Eternities Commander (EOC) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Eumidian Hatchery: {B} and a hatchling counter for 1 life; a flying
/// Insect for each as it's put into the graveyard.
#[test]
fn eumidian_hatchery_hatches_as_it_dies() {
    let build = |n| {
        Scenario::new()
            .battlefield(P0, &[EUMIDIAN_HATCHERY, ZURAN_ORB])
            .counters(
                P0,
                &EUMIDIAN_HATCHERY,
                CounterKind::Named("hatchling".into()),
                n,
            )
            .build()
    };
    let insects = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| o.id)
            .collect()
    };
    let sacrifice = |s: &GameState| {
        let orb = bf(s, P0, &ZURAN_ORB);
        let i = ability_index(s, orb, "Sacrifice");
        let land = bf(s, P0, &EUMIDIAN_HATCHERY);
        resolve_stack(&activate(s, P0, orb, i, vec![], sacrificing(land)).unwrap())
    };
    assert!(insects(&sacrifice(&build(0))).is_empty());
    let s = build(2);
    let land = bf(&s, P0, &EUMIDIAN_HATCHERY);
    let s = activate(&s, P0, land, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let s = sacrifice(&s);
    let tokens = insects(&s);
    assert_eq!(tokens.len(), 3);
    assert_eq!(pt(&s, tokens[0]), (1, 1));
    assert!(s.has_keyword(tokens[0], Keyword::Flying));
    assert_eq!(
        s.characteristics(tokens[0]).unwrap().colors,
        vec![Color::Black]
    );
}

/// Festering Thicket, Glittering Massif: tapped, two basic land types,
/// cycling {2}.
#[test]
fn cycling_duals_enter_tapped_and_cycle() {
    for (card, types) in [
        (FESTERING_THICKET, ["Swamp", "Forest"]),
        (GLITTERING_MASSIF, ["Mountain", "Plains"]),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Colorless, 2)
            .library(P0, &[SHOCK])
            .build();
        let land = play_land(&s, P0, &card);
        let id = bf(&land, P0, &card);
        assert!(land.object(id).unwrap().tapped);
        for t in types {
            assert!(land.characteristics(id).unwrap().has_subtype(t));
        }
        let s = resolve_top(&cycle(&s, P0, &card));
        assert!(s.find_in_hand(P0, &SHOCK).is_some());
    }
}

/// Radiant Summit, Vernal Fen: tapped unless you control two basic lands.
#[test]
fn battle_duals_want_two_basic_lands() {
    for card in [RADIANT_SUMMIT, VERNAL_FEN] {
        for (lands, tapped) in [
            (vec![FOREST, GLITTERING_MASSIF], true),
            (vec![FOREST, FOREST], false),
        ] {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(&card))
                .battlefield(P0, &lands)
                .battlefield(P1, &[FOREST, FOREST])
                .build();
            let s = play_land(&s, P0, &card);
            assert_eq!(s.object(bf(&s, P0, &card)).unwrap().tapped, tapped);
        }
    }
}
