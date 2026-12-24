//! Behaviour tests for the Invasion (INV) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn sacrifice_lands_enter_tapped_and_make_their_colors() {
    use ManaType::{Black, Blue, Green, Red, White};
    for (card, one, two) in [
        (ANCIENT_SPRING, Blue, [White, Black]),
        (GEOTHERMAL_CREVICE, Red, [Black, Green]),
        (IRRIGATION_DITCH, White, [Green, Blue]),
        (SULFUR_VENT, Black, [Blue, Red]),
        (TINDER_FARM, Green, [Red, White]),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_land(&s, P0, &card);
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(id).unwrap().tapped);

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        let t = activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(one), 1);
        assert_eq!(t.player(P0).mana_pool.total(), 1);
        let t = activate(&s, P0, id, 2, vec![], Payment::from_pool()).unwrap();
        for m in two {
            assert_eq!(t.player(P0).mana_pool.get(m), 1);
        }
        assert_eq!(t.player(P0).mana_pool.total(), 2);
        assert!(t.find_in_graveyard(P0, &card).is_some());
    }
}

#[test]
fn archaeological_dig_taps_for_colorless_or_is_sacrificed_for_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHAEOLOGICAL_DIG])
        .build();
    let id = s.find_on_battlefield(P0, &ARCHAEOLOGICAL_DIG).unwrap();
    let t = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let t = activate_for_mana(&s, P0, id, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(t.find_in_graveyard(P0, &ARCHAEOLOGICAL_DIG).is_some());
}

#[test]
fn keldon_necropolis_sacrifices_a_creature_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_NECROPOLIS])
        .permanent(
            P0,
            CardDefinition::creature(
                OracleId::new("test-10-goat"),
                "Goat",
                "{G}",
                &["Goat"],
                0,
                1,
            ),
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let land = s.find_on_battlefield(P0, &KELDON_NECROPOLIS).unwrap();
    let goat = s.find_on_battlefield_named(P0, "Goat").unwrap();
    let i = ability_index(&s, land, "2 damage");
    let target = vec![Target::Player(P1)];
    assert!(activate(&s, P0, land, i, target.clone(), Payment::from_pool()).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(goat)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, land, i, target, pay).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_on_battlefield_named(P0, "Goat").is_none());
}
