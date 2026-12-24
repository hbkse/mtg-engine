//! Behaviour tests for the green cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn rootpath_purifier_makes_your_lands_basic_in_play_and_in_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTPATH_PURIFIER, WASTELAND])
        .battlefield(P1, &[WASTELAND])
        .hand(P0, &[RAMPANT_GROWTH])
        .library(P0, &[URZAS_MINE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let basic = |id| {
        s.characteristics(id)
            .unwrap()
            .supertypes
            .contains(&Supertype::Basic)
    };
    assert!(basic(bf(&s, P0, &WASTELAND)));
    assert!(!basic(bf(&s, P1, &WASTELAND)), "an opponent's");
    // Rampant Growth finds any land.
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let mine = find_in_library(&s, P0, &URZAS_MINE).unwrap();
    let s = choose(&s, P0, vec![mine]);
    let mine = bf(&s, P0, &URZAS_MINE);
    assert!(s.object(mine).unwrap().tapped);
    assert!(
        s.characteristics(mine)
            .unwrap()
            .supertypes
            .contains(&Supertype::Basic)
    );
}

#[test]
fn titania_plays_forests_from_the_graveyard_for_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[TITANIA_NATURES_FORCE])
        .graveyard(P0, &[FOREST, ISLAND])
        .hand(P0, &[MURDER])
        .library(P0, &[PLAINS; 4])
        .mana(P0, ManaType::Black, 3)
        .build();
    let play = |card: &OracleId| {
        let land = s.find_in_graveyard(P0, card).unwrap();
        apply(
            &s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(play(&ISLAND).is_err());
    let s = resolve_top(&play(&FOREST).unwrap());
    let elemental = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!(pt(&s, elemental), (5, 3));
    let target = vec![Target::Object(elemental)];
    let s = resolve_top(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(option(&s, P0, 0).player(P0).library.len(), 4);
    assert_eq!(option(&s, P0, 1).player(P0).library.len(), 1);
}
