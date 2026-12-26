//! Eventide (EVE) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A filter land: "{T}: Add {C}. {A/B}, {T}: Add {A}{A}, {A}{B}, or {B}{B}."
fn check_filter_land(land: OracleId, hybrid: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .mana(P0, hybrid[0], 1)
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let c = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    for mana in [
        vec![hybrid[0], hybrid[0]],
        vec![hybrid[0], hybrid[1]],
        vec![hybrid[1], hybrid[1]],
    ] {
        let r = apply(
            &s,
            GameAction::activate(P0, id, 1)
                .payment(Payment {
                    additional: vec![AdditionalCost::ManaCombination {
                        source: id,
                        ability: 1,
                        mana: mana.clone(),
                    }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        assert_eq!(r.player(P0).mana_pool.total(), 2, "{mana:?}");
        assert!(r.object(id).unwrap().tapped);
    }
    let other = [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .find(|m| !hybrid.contains(m))
    .unwrap();
    assert!(
        apply(
            &s,
            GameAction::activate(P0, id, 1)
                .payment(Payment {
                    additional: vec![AdditionalCost::ManaCombination {
                        source: id,
                        ability: 1,
                        mana: vec![other, other],
                    }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "another colour isn't allowed"
    );
    // Without a mana of its colours to pay the hybrid cost it can't be used.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    assert!(
        apply(
            &s,
            GameAction::activate(P0, id, 1)
                .payment(Payment {
                    additional: vec![AdditionalCost::ManaCombination {
                        source: id,
                        ability: 1,
                        mana: vec![hybrid[0], hybrid[0]],
                    }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn cascade_bluffs_filters_blue_and_red() {
    check_filter_land(CASCADE_BLUFFS, [ManaType::Blue, ManaType::Red]);
}

#[test]
fn fetid_heath_filters_white_and_black() {
    check_filter_land(FETID_HEATH, [ManaType::White, ManaType::Black]);
}

#[test]
fn flooded_grove_filters_green_and_blue() {
    check_filter_land(FLOODED_GROVE, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn rugged_prairie_filters_red_and_white() {
    check_filter_land(RUGGED_PRAIRIE, [ManaType::Red, ManaType::White]);
}

#[test]
fn twilight_mire_filters_black_and_green() {
    check_filter_land(TWILIGHT_MIRE, [ManaType::Black, ManaType::Green]);
}

/// Springjack Pasture: "{4}, {T}: Create a 0/1 white Goat creature token."
#[test]
fn springjack_pasture_makes_goats() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRINGJACK_PASTURE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let p = s.find_on_battlefield(P0, &SPRINGJACK_PASTURE).unwrap();
    let i = ability_index(&s, p, "Create a 0/1 white Goat");
    let s = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    let goats = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goat Token")
        .count();
    assert_eq!(goats, 1);
}

/// "{T}, Sacrifice X Goats: Add X mana of any one color. You gain X life." A
/// mana ability: no stack, and any Goats count (not only its own).
#[test]
fn springjack_pasture_sacrifices_goats_for_mana_and_life() {
    let goat = || CardDefinition::creature_token("Goat", &[Color::White], &["Goat"], 0, 1);
    let s = Scenario::new()
        .battlefield(P0, &[SPRINGJACK_PASTURE])
        .permanent(P0, goat())
        .permanent(P0, goat())
        .permanent(P0, goat())
        .build();
    let p = s.find_on_battlefield(P0, &SPRINGJACK_PASTURE).unwrap();
    let goats: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Goat Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index_of_mana(&s, p);
    let r = apply(
        &s,
        GameAction::activate(P0, p, i)
            .payment(Payment {
                additional: goats[..2]
                    .iter()
                    .map(|g| AdditionalCost::Sacrifice(*g))
                    .collect(),
                ..Payment::default()
            })
            .x(2)
            .mana_choice(ManaType::Green)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(r.stack.is_empty(), "a mana ability doesn't use the stack");
    assert_eq!(r.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(r.player(P0).life, 22);
    assert!(r.object(goats[2]).is_some());
    assert!(r.object(goats[0]).is_none() && r.object(goats[1]).is_none());
}

#[test]
fn springjack_pasture_with_no_goats_adds_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRINGJACK_PASTURE])
        .build();
    let p = s.find_on_battlefield(P0, &SPRINGJACK_PASTURE).unwrap();
    let i = ability_index_of_mana(&s, p);
    let r = apply(
        &s,
        GameAction::activate(P0, p, i)
            .x(0)
            .mana_choice(ManaType::Green)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(r.player(P0).mana_pool.total(), 0);
    assert_eq!(r.player(P0).life, 20);
}

/// The index of the Pasture's third ability (the mana ability that sacrifices
/// Goats); mana abilities have no text.
fn ability_index_of_mana(s: &GameState, p: ObjectId) -> usize {
    s.abilities_of(p)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability && a.costs.len() == 2))
        .unwrap()
}

/// Rule 107.3a: as many Goats as a spell needs mana; only the player gives
/// them up, so paying by itself leaves them.
#[test]
fn springjack_pasture_pays_for_a_spell() {
    let goat = || CardDefinition::creature_token("Goat", &[Color::White], &["Goat"], 0, 1);
    let s = Scenario::new()
        .battlefield(P0, &[SPRINGJACK_PASTURE])
        .permanent(P0, goat())
        .permanent(P0, goat())
        .permanent(P0, goat())
        .permanent(P0, goat())
        .hand(P0, &[DIVINATION])
        .build();
    let spell = s.find_in_hand(P0, &DIVINATION).unwrap();
    assert!(queries::auto_payment(&s, &GameAction::cast(P0, spell).build()).is_err());
    let cast = queries::cast_action(&s, spell, false, None).unwrap();
    let s = apply(&s, cast, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.permanents().count(), 2);
}
