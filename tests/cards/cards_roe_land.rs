//! Behaviour tests for the Rise of the Eldrazi (ROE) lands: each test taps
//! or casts with the land and checks the result against its oracle text and
//! rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Eldrazi Temple: "{T}: Add {C}." and "{T}: Add {C}{C}. Spend this mana
/// only to cast colorless Eldrazi spells or activate abilities of colorless
/// Eldrazi."
#[test]
fn eldrazi_temple_adds_one_or_two_colorless() {
    let s = Scenario::new().battlefield(P0, &[ELDRAZI_TEMPLE]).build();
    let temple = s.find_on_battlefield(P0, &ELDRAZI_TEMPLE).unwrap();
    let plain = activate(&s, P0, temple, 0, vec![], Payment::default()).unwrap();
    assert_eq!(plain.player(P0).mana_pool.total(), 1);
    let double = activate(&s, P0, temple, 1, vec![], Payment::default()).unwrap();
    assert_eq!(double.player(P0).mana_pool.total(), 2);
}

/// Eldrazi Temple: its {C}{C} casts a colorless Eldrazi spell (Ulamog's
/// Crusher, {8}) but not a colorless non-Eldrazi spell.
#[test]
fn eldrazi_temple_mana_pays_for_colorless_eldrazi_spells() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ELDRAZI_TEMPLE,
                ELDRAZI_TEMPLE,
                ELDRAZI_TEMPLE,
                ELDRAZI_TEMPLE,
            ],
        )
        .hand(P0, &[ULAMOGS_CRUSHER, HEDRON_MATRIX])
        .build();
    let temples = s.find_all_on_battlefield(P0, &ELDRAZI_TEMPLE);
    let mut s = s;
    for t in &temples {
        s = activate(&s, P0, *t, 1, vec![], Payment::default()).unwrap();
    }
    assert_eq!(s.player(P0).mana_pool.total(), 8);
    assert!(try_cast(&s, P0, &HEDRON_MATRIX, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULAMOGS_CRUSHER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ULAMOGS_CRUSHER).is_some());
}

/// Eldrazi Temple: its {C}{C} pays for an ability of a colorless Eldrazi on
/// the battlefield (Spawnsire of Ulamog's {4}), but not for another source's.
#[test]
fn eldrazi_temple_mana_pays_for_colorless_eldrazi_abilities() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ELDRAZI_TEMPLE,
                ELDRAZI_TEMPLE,
                SPAWNSIRE_OF_ULAMOG,
                KEENING_STONE,
            ],
        )
        .build();
    let temples = s.find_all_on_battlefield(P0, &ELDRAZI_TEMPLE);
    let sire = s.find_on_battlefield(P0, &SPAWNSIRE_OF_ULAMOG).unwrap();
    let stone = s.find_on_battlefield(P0, &KEENING_STONE).unwrap();
    let mut s = s;
    for t in &temples {
        s = activate(&s, P0, *t, 1, vec![], Payment::default()).unwrap();
    }
    let i = ability_index(&s, sire, "Eldrazi Spawn");
    assert!(
        activate(
            &s,
            P0,
            stone,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact that isn't an Eldrazi"
    );
    let s = resolve_top(&activate(&s, P0, sire, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Eldrazi Spawn Token")
            .count(),
        2
    );
}

/// Eldrazi Temple: a colored Eldrazi spell (Nest Invader is green) isn't paid
/// for by the restricted mana, but a devoid one (Eldrazi Skyspawner has no
/// color) is.
#[test]
fn eldrazi_temple_mana_doesnt_pay_for_colored_eldrazi() {
    for (card, other, castable) in [
        (NEST_INVADER, ManaType::Green, false),
        (ELDRAZI_SKYSPAWNER, ManaType::Blue, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[ELDRAZI_TEMPLE])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, other, 1)
            .build();
        let temple = s.find_on_battlefield(P0, &ELDRAZI_TEMPLE).unwrap();
        let s = activate(&s, P0, temple, 1, vec![], Payment::default()).unwrap();
        // {1}{G} / {2}{U}: the colored symbol from the pool, the rest from the
        // temple.
        assert_eq!(
            try_cast(&s, P0, &card, vec![], Payment::from_pool()).is_ok(),
            castable,
            "{card:?}"
        );
    }
}
