//! Behaviour tests for the green Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn night_soil_takes_two_creatures_from_one_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHT_SOIL])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let soil = bf(&s, P0, &NIGHT_SOIL);
    let mine = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = [HILL_GIANT, CRAW_WURM].map(|c| s.find_in_graveyard(P1, &c).unwrap());
    let i = ability_index(&s, soil, "single graveyard");
    let with = |cards: [ObjectId; 2]| {
        let payment = Payment {
            additional: cards.into_iter().map(AdditionalCost::Exile).collect(),
            ..Payment::from_pool()
        };
        activate(&s, P0, soil, i, vec![], payment)
    };
    assert!(with([mine, theirs[0]]).is_err());
    let s = resolve_top(&with(theirs).unwrap());
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
}

#[test]
fn thelons_curse_charges_blue_for_each_creature() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[THELONS_CURSE])
            .battlefield_tapped(P1, &[AIR_ELEMENTAL, FLYING_MEN, GRIZZLY_BEARS])
            .battlefield(P1, &[ISLAND]),
        P1,
    );
    let men = bf(&s, P1, &FLYING_MEN);
    assert!(s.object(men).unwrap().tapped);
    assert!(!s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
    let s = choose(&resolve_top(&s), P1, vec![men]);
    let s = pay(&s, P1, Some(Payment::tap(&[bf(&s, P1, &ISLAND)])));
    assert!(!s.object(men).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &AIR_ELEMENTAL)).unwrap().tapped);
}
