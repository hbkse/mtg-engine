//! Legends (LEG): land cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn hammerheim_takes_every_landwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMERHEIM])
        .battlefield(P1, &[BOG_WRAITH])
        .build();
    let id = s.find_on_battlefield(P0, &HAMMERHEIM).unwrap();
    let wraith = s.find_on_battlefield(P1, &BOG_WRAITH).unwrap();
    assert!(s.has_keyword(wraith, Keyword::Swampwalk));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            1,
            vec![Target::Object(wraith)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.has_keyword(wraith, Keyword::Swampwalk));
}

/// Adventurers' Guildhouse: its controller's green legendary creatures band
/// with other legendary creatures, of any color.
#[test]
fn adventurers_guildhouse_bands_legendary_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                ADVENTURERS_GUILDHOUSE,
                TORSTEN_VON_URSUS,
                JEDIT_OJANEN,
                BARKTOOTH_WARBEARD,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let [torsten, jedit, barktooth, bears] = [
        &TORSTEN_VON_URSUS,
        &JEDIT_OJANEN,
        &BARKTOOTH_WARBEARD,
        &GRIZZLY_BEARS,
    ]
    .map(|c| bf(&s, P0, c));
    let all = [torsten, jedit, barktooth, bears];
    let ok = |band: &[ObjectId]| try_attack_banding(&s, P0, &all, &[band], P1).is_ok();
    assert!(ok(&[torsten, jedit, barktooth]));
    assert!(!ok(&[jedit, barktooth]), "neither is green");
    assert!(!ok(&[torsten, bears]));
}

/// The five lands, each its own color.
#[test]
fn the_banding_lands_each_see_their_color() {
    // Torsten is green and white, Jedit white and blue, Barktooth black and
    // red.
    for (land, has) in [
        (ADVENTURERS_GUILDHOUSE, [true, false, false]),
        (CATHEDRAL_OF_SERRA, [true, true, false]),
        (SEAFARERS_QUAY, [false, true, false]),
        (UNHOLY_CITADEL, [false, false, true]),
        (MOUNTAIN_STRONGHOLD, [false, false, true]),
    ] {
        let legends = [TORSTEN_VON_URSUS, JEDIT_OJANEN, BARKTOOTH_WARBEARD];
        let s = Scenario::new()
            .battlefield(P0, &legends)
            .battlefield(P0, &[land.clone(), GRIZZLY_BEARS])
            .battlefield(P1, &legends)
            .build();
        let bands = |player, card| {
            let c = s.characteristics(bf(&s, player, card)).unwrap();
            c.abilities
                .iter()
                .any(|a| matches!(a, Ability::BandsWithOther(_)))
        };
        for (legend, has) in legends.iter().zip(has) {
            assert_eq!(bands(P0, legend), has, "{land} {legend}");
            assert!(!bands(P1, legend));
        }
        assert!(!bands(P0, &GRIZZLY_BEARS));
    }
}

/// Tolaria: only during an upkeep step, anyone's; the creature loses banding
/// and "bands with other" until end of turn.
#[test]
fn tolaria_takes_banding_during_an_upkeep() {
    let scenario = || {
        Scenario::new().battlefield(P0, &[TOLARIA]).battlefield(
            P1,
            &[BENALISH_HERO, TORSTEN_VON_URSUS, ADVENTURERS_GUILDHOUSE],
        )
    };
    let s = scenario().build();
    let hero = |s: &GameState| Target::Object(bf(s, P1, &BENALISH_HERO));
    assert!(use_ability(&s, P0, &TOLARIA, "loses banding", vec![hero(&s)]).is_err());
    let s = at_upkeep_of(scenario(), P1);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&use_ability(&s, P0, &TOLARIA, "loses banding", vec![hero(&s)]).unwrap());
    assert!(!s.has_keyword(bf(&s, P1, &BENALISH_HERO), Keyword::Banding));
    let s = at_upkeep_of(scenario(), P0);
    let torsten = bf(&s, P1, &TORSTEN_VON_URSUS);
    let other = |s: &GameState| {
        s.characteristics(torsten)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::BandsWithOther(_)))
    };
    assert!(other(&s));
    let on = vec![Target::Object(torsten)];
    let s = resolve_top(&use_ability(&s, P0, &TOLARIA, "loses banding", on).unwrap());
    assert!(!other(&s));
}
