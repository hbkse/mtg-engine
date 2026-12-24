//! Rivals of Ixalan (RIX): colorless cards and lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn alive(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

fn is_land(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id)
        .unwrap()
        .types
        .contains(&CardType::Land)
}

/// The index of `source`'s `n`th mana ability.
fn mana_index(s: &GameState, source: ObjectId, n: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .nth(n)
        .map(|(i, _)| i)
        .unwrap()
}

// ----- Awakened Amalgam ---------------------------------------------------

#[test]
fn awakened_amalgam_counts_differently_named_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[AWAKENED_AMALGAM, FOREST, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[MOUNTAIN])
        .build();
    let me = s.find_on_battlefield(P0, &AWAKENED_AMALGAM).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(2)));
    let s = play_land(&s, P0, &MOUNTAIN);
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(3)));
}

// ----- Azor's Gateway / Sanctum of the Sun --------------------------------

#[test]
fn azors_gateway_exiles_cards_and_transforms_at_five_mana_values() {
    let known = [
        FOREST,
        SAVANNAH_LIONS,
        GRIZZLY_BEARS,
        HILL_GIANT,
        SERRA_ANGEL,
    ];
    let s = Scenario::new()
        .battlefield(P0, &[AZORS_GATEWAY_SANCTUM_OF_THE_SUN, PLAINS])
        .hand(P0, &known)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let gateway = s
        .find_on_battlefield(P0, &AZORS_GATEWAY_SANCTUM_OF_THE_SUN)
        .unwrap();
    let mut s = s;
    for (n, card) in known.iter().enumerate() {
        let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
        let i = ability_index(&s, gateway, "Draw a card, then exile");
        let a = activate(&s, P0, gateway, i, vec![], Payment::tap(&[plains])).unwrap();
        let a = resolve_top(&a);
        let id = a.find_in_hand(P0, card).unwrap();
        s = choose(&a, P0, vec![id]);
        assert_eq!(is_land(&s, gateway), n == 4, "after {} exiled", n + 1);
        if n == 4 {
            assert_eq!(s.player(P0).life, 25);
            break;
        }
        // Untap on the next turn of yours.
        let turn = s.turn.number;
        let done = |s: &GameState| {
            matches!(s.pending, Some(Decision::Discard { .. }))
                || (s.turn.active_player == P0
                    && s.turn.step == Step::PrecombatMain
                    && s.turn.number > turn)
        };
        s = advance_until(&s, done);
        // The hand may overflow at cleanup: discard what isn't needed.
        while let Some(Decision::Discard { count, .. }) = s.pending.clone() {
            let spare: Vec<ObjectId> = s
                .player(P0)
                .hand
                .iter()
                .copied()
                .filter(|id| match s.object(*id).unwrap().card.oracle_id.as_ref() {
                    Some(o) => !known.contains(o),
                    None => true,
                })
                .take(count)
                .collect();
            s = choose(&s, P0, spare);
            s = advance_until(&s, done);
        }
    }
}

#[test]
fn sanctum_of_the_sun_adds_mana_equal_to_your_life() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AZORS_GATEWAY_SANCTUM_OF_THE_SUN])
        .life(P0, 17)
        .build();
    let sanctum = s
        .find_on_battlefield(P0, &AZORS_GATEWAY_SANCTUM_OF_THE_SUN)
        .unwrap();
    let s = activate_for_mana(
        &s,
        P0,
        sanctum,
        mana_index(&s, sanctum, 0),
        Payment::default(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 17);
}

// ----- The Immortal Sun ---------------------------------------------------

#[test]
fn the_immortal_sun_stops_loyalty_abilities_and_pumps_your_team() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_IMMORTAL_SUN, ANGRATH_MINOTAUR_PIRATE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let angrath = s.find_on_battlefield(P0, &ANGRATH_MINOTAUR_PIRATE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, angrath, "+2:");
    assert!(
        activate(
            &s,
            P0,
            angrath,
            i,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(2), "only yours");
}

#[test]
fn the_immortal_sun_makes_spells_cheaper_and_draws_an_extra_card() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_IMMORTAL_SUN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[THE_IMMORTAL_SUN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P0).hand.len(), 2, "draw step plus the Sun");
}

// ----- Orazca Relic / Arch of Orazca --------------------------------------

#[test]
fn orazca_relic_sacrifices_only_with_the_citys_blessing() {
    for (others, ok) in [(9, true), (4, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ORAZCA_RELIC])
            .battlefield(P0, &vec![FOREST; others])
            .unknown_library(P0, 5)
            .build();
        let relic = s.find_on_battlefield(P0, &ORAZCA_RELIC).unwrap();
        // Ascend is static: any action gives the blessing.
        let s = resolve_top(&s);
        let i = ability_index(&s, relic, "Sacrifice this artifact");
        let r = activate(&s, P0, relic, i, vec![], Payment::default());
        assert_eq!(r.is_ok(), ok, "{others} others");
        if let Ok(r) = r {
            let r = resolve_top(&r);
            assert_eq!(r.player(P0).life, 23);
            assert_eq!(r.player(P0).hand.len(), 1);
            assert!(!alive(&r, relic));
        }
    }
}

#[test]
fn orazca_relic_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[ORAZCA_RELIC]).build();
    let relic = s.find_on_battlefield(P0, &ORAZCA_RELIC).unwrap();
    let s = activate(
        &s,
        P0,
        relic,
        mana_index(&s, relic, 0),
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn arch_of_orazca_draws_only_with_the_citys_blessing() {
    for (others, ok) in [(9, true), (4, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ARCH_OF_ORAZCA])
            .battlefield(P0, &vec![FOREST; others])
            .unknown_library(P0, 5)
            .build();
        let arch = s.find_on_battlefield(P0, &ARCH_OF_ORAZCA).unwrap();
        let forests: Vec<ObjectId> = s.find_all_on_battlefield(P0, &FOREST);
        let s = resolve_top(&s);
        let i = ability_index(&s, arch, "Draw a card");
        let r = activate(
            &s,
            P0,
            arch,
            i,
            vec![],
            Payment::tap(&forests[..5.min(forests.len())]),
        );
        assert_eq!(r.is_ok(), ok, "{others} others");
        if let Ok(r) = r {
            assert_eq!(resolve_top(&r).player(P0).hand.len(), 1);
        }
    }
}

// ----- Silent Gravestone --------------------------------------------------

#[test]
fn silent_gravestone_protects_graveyards_and_exiles_them_on_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_GRAVESTONE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FLOOD_OF_RECOLLECTION])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FLOOD_OF_RECOLLECTION,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "cards in graveyards can't be targeted"
    );
    let stone = s.find_on_battlefield(P0, &SILENT_GRAVESTONE).unwrap();
    let mut s = s;
    s.players[0].mana_pool.add(ManaType::Colorless, 4);
    let i = ability_index(&s, stone, "Exile this artifact");
    let s = resolve_top(&activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap());
    assert!(!alive(&s, stone));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 2, "Flood and the drawn card");
}

// ----- Strider Harness ----------------------------------------------------

#[test]
fn strider_harness_gives_plus_one_plus_one_and_haste_when_equipped() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIDER_HARNESS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let harness = s.find_on_battlefield(P0, &STRIDER_HARNESS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, harness, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            harness,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Golden Guardian fights a bigger creature of its controller's, dies and
/// returns transformed into Gold-Forge Garrison, which makes a Golem.
#[test]
fn golden_guardian_dies_fighting_and_returns_as_gold_forge_garrison() {
    let brute =
        CardDefinition::creature(OracleId::new("rix-c-brute"), "Test Brute", "{0}", &[], 5, 5);
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON])
        .permanent(P0, brute)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let guardian = s
        .find_on_battlefield(P0, &GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON)
        .unwrap();
    let brute = s.find_on_battlefield_named(P0, "Test Brute").unwrap();
    let idx = ability_index(&s, guardian, "fights");
    let s = activate(
        &s,
        P0,
        guardian,
        idx,
        vec![Target::Object(brute)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = advance_until(&s, |s| s.stack.is_empty());
    let garrison = s
        .find_on_battlefield(P0, &GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON)
        .unwrap();
    assert!(is_land(&s, garrison), "returned transformed");
    assert_eq!(s.object(garrison).unwrap().controller, P0);
    assert!(alive(&s, brute));
    // Gold-Forge Garrison: {4}, {T}: a 4/4 Golem.
    let idx = ability_index(&s, garrison, "Golem");
    let s = resolve_top(&activate(&s, P0, garrison, idx, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Golem Token" && o.controller == P0)
    );
}

/// Ruling: if Golden Guardian leaves the battlefield before its ability
/// resolves, there is no fight and it doesn't return.
#[test]
fn golden_guardian_that_left_before_the_ability_resolves_neither_fights_nor_returns() {
    let brute =
        CardDefinition::creature(OracleId::new("rix-c-brute"), "Test Brute", "{0}", &[], 5, 5);
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON])
        .permanent(P0, brute)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let guardian = s
        .find_on_battlefield(P0, &GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON)
        .unwrap();
    let brute = s.find_on_battlefield_named(P0, "Test Brute").unwrap();
    let idx = ability_index(&s, guardian, "fights");
    let s = activate(
        &s,
        P0,
        guardian,
        idx,
        vec![Target::Object(brute)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = s;
    for _ in 0..2 {
        let guardian = s
            .find_on_battlefield(P0, &GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON)
            .unwrap();
        s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(guardian)],
            Payment::from_pool(),
        );
    }
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(
        s.find_on_battlefield(P0, &GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON)
            .is_none()
    );
    assert!(
        s.find_in_graveyard(P0, &GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON)
            .is_some()
    );
    assert_eq!(s.object(brute).unwrap().damage, 0, "no fight");
}
