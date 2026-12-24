//! Behaviour tests for the colorless cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn removing(from: ObjectId, kind: CounterKind) -> Payment {
    Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(from, kind, 1)])],
        ..Payment::from_pool()
    }
}

#[test]
fn hexavus_trades_counters_for_flying_counters_and_back() {
    let s = Scenario::new()
        .hand(P0, &[HEXAVUS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let s = resolve_top(&cast(&s, P0, &HEXAVUS, vec![], Payment::from_pool()));
    let hexavus = bf(&s, P0, &HEXAVUS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, hexavus), (6, 6));
    let give = ability_index(&s, hexavus, "Put a flying counter");
    let take = ability_index(&s, hexavus, "Put a +1/+1 counter");
    let own = || removing(hexavus, CounterKind::PlusOnePlusOne);
    let to = |id| vec![Target::Object(id)];
    assert!(activate(&s, P0, hexavus, give, to(hexavus), own()).is_err());
    let s = resolve_top(&activate(&s, P0, hexavus, give, to(bears), own()).unwrap());
    assert_eq!(pt(&s, hexavus), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let flying = CounterKind::Named("flying".into());
    assert!(
        activate(&s, P0, hexavus, take, vec![], own()).is_err(),
        "from another creature"
    );
    let paid = removing(bears, flying);
    let s = resolve_top(&activate(&s, P0, hexavus, take, vec![], paid).unwrap());
    assert_eq!(pt(&s, hexavus), (6, 6));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn machine_gods_effigy_copies_a_creature_as_a_mere_artifact() {
    let s = Scenario::new()
        .hand(P0, &[MACHINE_GODS_EFFIGY])
        .battlefield(P1, &[SILVER_MYR, SMUGGLERS_COPTER, LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MACHINE_GODS_EFFIGY,
        vec![],
        Payment::from_pool(),
    ));
    let plain = choose(&s, P0, vec![]);
    let effigy = bf(&plain, P0, &MACHINE_GODS_EFFIGY);
    assert_eq!(plain.abilities_of(effigy).len(), 2, "itself");
    let s = choose(&s, P0, vec![elves]);
    let copy = s
        .find_on_battlefield_named(P0, "Llanowar Elves")
        .expect("a copy");
    assert!(!s.is_creature(copy));
    let is = s.characteristics(copy).unwrap();
    assert_eq!(is.types, vec![CardType::Artifact]);
    assert!(!is.has_subtype("Elf"));
    // The Elves' own mana ability, and the blue one: neither is held up by
    // summoning sickness, which is for creatures.
    assert_eq!(s.abilities_of(copy).len(), 2);
    let s = activate(&s, P0, copy, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.units[0].kind, ManaType::Blue);
}

#[test]
fn scavenged_brawler_gives_its_strengths_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SCAVENGED_BRAWLER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let brawler = s.player(P0).graveyard[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, brawler, "Exile this card");
    let target = vec![Target::Object(bears)];
    let s = activate(&s, P0, brawler, i, target, Payment::from_pool()).unwrap();
    assert_eq!(s.exile.len(), 1, "exiled as a cost");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (6, 6));
    for keyword in [
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Lifelink,
    ] {
        assert!(s.has_keyword(bears, keyword), "{keyword:?}");
    }
}

#[test]
fn smelting_vat_melts_an_artifact_into_two_cheaper_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[SMELTING_VAT, GILDED_LOTUS])
        .library(
            P0,
            &[
                SOL_RING,
                MIND_STONE,
                DARKSTEEL_INGOT,
                MEMNITE,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                BLACK_LOTUS,
            ],
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let vat = bf(&s, P0, &SMELTING_VAT);
    let lotus = bf(&s, P0, &GILDED_LOTUS);
    let i = ability_index(&s, vat, "Sacrifice another");
    assert!(activate(&s, P0, vat, i, vec![], sacrificing(vat)).is_err());
    let s = resolve_top(&activate(&s, P0, vat, i, vec![], sacrificing(lotus)).unwrap());
    let find = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let pick = |objects| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![find(&MEMNITE)]).is_err(), "a creature");
    assert!(pick(vec![find(&BLACK_LOTUS)]).is_err(), "the ninth card");
    // The Lotus's mana value is 5: 3 + 2 is fine, three cards aren't.
    assert!(
        pick(vec![
            find(&SOL_RING),
            find(&MIND_STONE),
            find(&DARKSTEEL_INGOT)
        ])
        .is_err()
    );
    let s = pick(vec![find(&DARKSTEEL_INGOT), find(&MIND_STONE)]).unwrap();
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_INGOT).is_some());
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert_eq!(s.player(P0).library.len(), 7);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&BLACK_LOTUS)
    );
}

#[test]
fn smelting_vat_limits_the_total_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SMELTING_VAT, DARKSTEEL_INGOT])
        .library(P0, &[SOL_RING, MIND_STONE, DARKSTEEL_INGOT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let vat = bf(&s, P0, &SMELTING_VAT);
    let ingot = bf(&s, P0, &DARKSTEEL_INGOT);
    let i = ability_index(&s, vat, "Sacrifice another");
    let s = resolve_top(&activate(&s, P0, vat, i, vec![], sacrificing(ingot)).unwrap());
    let find = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let too_much = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find(&DARKSTEEL_INGOT), find(&SOL_RING)],
    };
    assert!(apply(&s, too_much, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![find(&SOL_RING), find(&MIND_STONE)]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
}

#[test]
fn staff_of_titania_counts_forests_and_makes_more() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .attached(P0, &STAFF_OF_TITANIA, P0, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let dryad = s
        .find_on_battlefield_named(P0, "Forest Dryad Token")
        .expect("the token");
    assert!(s.is_creature(dryad));
    assert_eq!(pt(&s, bears), (5, 5), "it's a Forest");
    let tap = activate(&s, P0, dryad, 0, vec![], Payment::from_pool());
    assert!(tap.is_err(), "summoning sick");
}

#[test]
fn thopter_shop_draws_once_a_turn_for_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MURDER, MURDER, MURDER])
        .battlefield(P0, &[THOPTER_SHOP, GRIZZLY_BEARS, ORNITHOPTER, MEMNITE])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Black, 9)
        .build();
    let kill = |s: &GameState, what: &OracleId| {
        let target = vec![Target::Object(bf(s, P0, what))];
        resolve_stack(&cast(s, P0, &MURDER, target, Payment::from_pool()))
    };
    let s = kill(&s, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).library.len(), 4, "not an artifact");
    let s = kill(&s, &ORNITHOPTER);
    assert_eq!(s.player(P0).library.len(), 3);
    let s = kill(&s, &MEMNITE);
    assert_eq!(s.player(P0).library.len(), 3, "once each turn");
}

#[test]
fn thopter_shop_makes_a_thopter() {
    let s = Scenario::new()
        .battlefield(P0, &[THOPTER_SHOP])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &THOPTER_SHOP, "Thopter", vec![]).unwrap());
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert_eq!(pt(&s, thopter), (1, 1));
    assert!(s.has_keyword(thopter, Keyword::Flying));
}

#[test]
fn urzas_workshop_with_metalcraft_counts_urzas_lands() {
    let board = |artifacts: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[URZAS_WORKSHOP, URZAS_MINE, URZAS_TOWER, FOREST])
            .battlefield(P0, artifacts)
            .battlefield(P1, &[URZAS_MINE])
            .build()
    };
    let tap = |s: &GameState, i| {
        let shop = bf(s, P0, &URZAS_WORKSHOP);
        activate(s, P0, shop, i, vec![], Payment::from_pool())
            .map(|s| s.player(P0).mana_pool.units.len())
    };
    let two = board(&[SOL_RING, MEMNITE]);
    assert!(tap(&two, 1).is_err());
    assert_eq!(tap(&two, 0).unwrap(), 1);
    let three = board(&[SOL_RING, MEMNITE, MIND_STONE]);
    assert_eq!(tap(&three, 1).unwrap(), 3, "itself among them");
}

#[test]
fn wondrous_crucible_mills_then_casts_a_copy_of_a_random_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[WONDROUS_CRUCIBLE])
        .library(P0, &[FOREST, SERRA_ANGEL, FOREST])
        .graveyard(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "lands stay");
    exiled(&s, &SERRA_ANGEL);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the copy, got {:?}", s.pending);
    };
    let s = resolve_top(&cast_from(&s, P0, *copy, vec![], free()).unwrap());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.object(angel).unwrap().card.is_token);
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn wondrous_crucible_wards_your_permanents() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WONDROUS_CRUCIBLE, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P1, &[SHATTER])
        .mana(P1, ManaType::Red, 4)
        .build();
    let shatter = |s: &GameState, player| {
        let ring = vec![Target::Object(bf(s, player, &SOL_RING))];
        cast(s, P1, &SHATTER, ring, Payment::from_pool())
    };
    assert_eq!(shatter(&s, P1).stack.len(), 1);
    let s = resolve_top(&shatter(&s, P0));
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty(), "countered");
    let paid = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(paid.find_on_battlefield(P0, &SOL_RING).is_none());
}
