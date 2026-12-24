//! Behaviour tests for the green Battle for Zendikar (BFZ) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Pays with this source's mana ability, choosing the colour.
fn tap_for(source: ObjectId, ability: usize, color: ManaType) -> Payment {
    Payment {
        mana_sources: vec![ManaSource::new(source, ability, Some(color))],
        ..Payment::default()
    }
}

fn landfall_position(card: OracleId, land: OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[card])
        .hand(P0, &[land])
        .build()
}

// ----- Vanilla and keyword creatures -----

#[test]
fn plain_creatures_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODHUNTER_WURM, GIANT_MANTIS, PLATED_CRUSHER])
        .build();
    assert_eq!(s.power(bf(&s, P0, &BROODHUNTER_WURM)), Some(4));
    assert!(s.has_keyword(bf(&s, P0, &GIANT_MANTIS), Keyword::Reach));
    let c = bf(&s, P0, &PLATED_CRUSHER);
    assert!(s.has_keyword(c, Keyword::Trample) && s.has_keyword(c, Keyword::Hexproof));
}

// ----- Landfall creatures -----

#[test]
fn landfall_pumps() {
    for (card, bonus) in [
        (SCYTHE_LEOPARD, 1),
        (SNAPPING_GNARLID, 1),
        (TERRITORIAL_BALOTH, 2),
    ] {
        let s = landfall_position(card.clone(), FOREST);
        let c = bf(&s, P0, &card);
        let before = s.power(c).unwrap();
        let s = settle(&play_land(&s, P0, &FOREST));
        assert_eq!(s.power(c), Some(before + bonus));
    }
}

#[test]
fn jaddi_offshoot_gains_life_on_landfall() {
    let s = landfall_position(JADDI_OFFSHOOT, FOREST);
    assert!(s.has_keyword(bf(&s, P0, &JADDI_OFFSHOOT), Keyword::Defender));
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(life(&s, P0), 21);
}

#[test]
fn murasa_ranger_grows_if_you_pay_on_landfall() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MURASA_RANGER])
            .hand(P0, &[FOREST])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = play_land(&build(), P0, &FOREST);
    let r = bf(&s, P0, &MURASA_RANGER);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(counters(&s, r), 2);
    let s = play_land(&build(), P0, &FOREST);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(counters(&s, bf(&s, P0, &MURASA_RANGER)), 0);
}

#[test]
fn oran_rief_hydra_gets_two_counters_for_a_forest_and_one_otherwise() {
    let s = landfall_position(ORAN_RIEF_HYDRA, FOREST);
    let h = bf(&s, P0, &ORAN_RIEF_HYDRA);
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(counters(&s, h), 2);
    let s = landfall_position(ORAN_RIEF_HYDRA, ISLAND);
    let h = bf(&s, P0, &ORAN_RIEF_HYDRA);
    let s = settle(&play_land(&s, P0, &ISLAND));
    assert_eq!(counters(&s, h), 1);
}

#[test]
fn undergrowth_champion_grows_and_shrugs_off_damage_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERGROWTH_CHAMPION])
        .hand(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let u = bf(&s, P0, &UNDERGROWTH_CHAMPION);
    // Without a counter, 3 damage kills the 2/2.
    let mut dead = s.clone();
    dead.priority = Some(P1);
    let dead = settle(&cast(
        &dead,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(u)],
        Payment::from_pool(),
    ));
    assert!(dead.find_in_graveyard(P0, &UNDERGROWTH_CHAMPION).is_some());
    // With one: the damage is prevented and the counter removed.
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(counters(&s, u), 1);
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(u)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, u), 0);
    assert_eq!(s.object(u).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &UNDERGROWTH_CHAMPION).is_some());
}

// ----- Beastcaller Savant, Lifespring Druid -----

#[test]
fn beastcaller_savant_mana_is_only_for_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BEASTCALLER_SAVANT, BEAR_CUB])
        .hand(P0, &[EXPEDITION_ENVOY, GIANT_GROWTH])
        .build();
    let b = bf(&s, P0, &BEASTCALLER_SAVANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(b, Keyword::Haste));
    // Not for an instant.
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![obj(cub)],
            tap_for(b, 1, ManaType::Green)
        )
        .is_err()
    );
    // A creature spell can use it.
    let s = settle(&cast(
        &s,
        P0,
        &EXPEDITION_ENVOY,
        vec![],
        tap_for(b, 1, ManaType::White),
    ));
    assert!(s.find_on_battlefield(P0, &EXPEDITION_ENVOY).is_some());
}

#[test]
fn lifespring_druid_pays_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[LIFESPRING_DRUID, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, EXPEDITION_ENVOY])
        .build();
    let d = bf(&s, P0, &LIFESPRING_DRUID);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![obj(cub)],
        tap_for(d, 0, ManaType::Green),
    ));
    assert_eq!(s.power(cub), Some(5));
}

// ----- Greenwarden of Murasa -----

#[test]
fn greenwarden_returns_a_card_when_it_enters_and_when_exiled_after_dying() {
    let s = Scenario::new()
        .hand(P0, &[GREENWARDEN_OF_MURASA])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &GREENWARDEN_OF_MURASA, vec![]));
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // Dying: exile it to return a card.
    let s = Scenario::new()
        .battlefield(P0, &[GREENWARDEN_OF_MURASA])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let g = bf(&s, P0, &GREENWARDEN_OF_MURASA);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let mut s = s;
    for _ in 0..2 {
        s.priority = Some(P1);
        s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(g)],
            Payment::from_pool(),
        ));
    }
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GREENWARDEN_OF_MURASA).is_none());
}

// ----- Spells -----

#[test]
fn infuse_with_the_elements_puts_counters_per_color_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[INFUSE_WITH_THE_ELEMENTS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &INFUSE_WITH_THE_ELEMENTS, vec![obj(cub)]));
    assert_eq!(counters(&s, cub), 3);
    assert!(s.has_keyword(cub, Keyword::Trample));
}

#[test]
fn natural_connection_and_nissas_renewal_fetch_basics_tapped() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_CONNECTION])
        .library(P0, &[BEAR_CUB, FOREST, FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let f = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast_pool(&s, &NATURAL_CONNECTION, vec![]));
    let s = choose(&s, P0, vec![f]);
    assert!(
        s.object(s.find_on_battlefield(P0, &FOREST).unwrap())
            .unwrap()
            .tapped
    );
    let s = Scenario::new()
        .hand(P0, &[NISSAS_RENEWAL])
        .library(P0, &[BEAR_CUB, FOREST, FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let all: Vec<ObjectId> = [FOREST, ISLAND, MOUNTAIN]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast_pool(&s, &NISSAS_RENEWAL, vec![]));
    let s = choose(&s, P0, all);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 27);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.tapped)
            .count(),
        3
    );
}

#[test]
fn reclaiming_vines_destroys_an_artifact_enchantment_or_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, BEAR_CUB, SHORT_SWORD])
        .hand(P0, &[RECLAIMING_VINES])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let sword = bf(&s, P1, &SHORT_SWORD);
    assert!(
        try_cast(
            &s,
            P0,
            &RECLAIMING_VINES,
            vec![obj(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &RECLAIMING_VINES, vec![obj(sword)]));
    assert!(s.find_in_graveyard(P1, &SHORT_SWORD).is_some());
}

#[test]
fn retreat_to_kazandu_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[RETREAT_TO_KAZANDU, BEAR_CUB])
            .hand(P0, &[FOREST])
            .build()
    };
    let s = build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play_land(&s, P0, &FOREST);
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = settle(&s);
    assert_eq!(counters(&s, cub), 1);
    let s = play_land(&build(), P0, &FOREST);
    let s = settle(&option(&s, P0, 1));
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn rot_shambler_grows_when_another_creature_you_control_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ROT_SHAMBLER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let rot = bf(&s, P0, &ROT_SHAMBLER);
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = bf(&s, P1, &BEAR_CUB);
    let bolt = |s: &GameState, t: ObjectId| {
        let mut s = s.clone();
        s.priority = Some(P1);
        settle(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(t)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s, theirs);
    assert_eq!(counters(&s, rot), 0, "not yours");
    let s = bolt(&s, mine);
    assert_eq!(counters(&s, rot), 1);
}

#[test]
fn seek_the_wilds_takes_a_creature_or_land_from_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[SEEK_THE_WILDS])
        .library(
            P0,
            &[LIGHTNING_BOLT, BEAR_CUB, GIANT_GROWTH, FOREST, ISLAND],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &SEEK_THE_WILDS, vec![]));
    let s = choose(&s, P0, vec![cub]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn swell_of_growth_pumps_and_may_put_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SWELL_OF_GROWTH, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SWELL_OF_GROWTH, vec![obj(cub)]));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.power(cub), Some(4));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Rally and converge -----

#[test]
fn tajuru_beastmaster_and_warcaller_pump_on_rally() {
    for (card, bonus) in [(TAJURU_BEASTMASTER, 1), (TAJURU_WARCALLER, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[card.clone(), BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[EXPEDITION_ENVOY])
            .mana(P0, ManaType::White, 1)
            .build();
        let cub = bf(&s, P0, &BEAR_CUB);
        let theirs = bf(&s, P1, &BEAR_CUB);
        let s = settle(&cast_pool(&s, &EXPEDITION_ENVOY, vec![]));
        assert_eq!(s.power(cub), Some(2 + bonus));
        assert_eq!(s.power(theirs), Some(2));
    }
}

#[test]
fn converge_creatures_enter_with_a_counter_per_color() {
    let s = Scenario::new()
        .hand(P0, &[TAJURU_STALWART, WOODLAND_WANDERER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TAJURU_STALWART,
        vec![],
        Payment::from_pool(),
    ));
    let t = bf(&s, P0, &TAJURU_STALWART);
    assert_eq!(counters(&s, t), 3);
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(4)));
    // One color: one counter, plus trample and vigilance.
    let s = Scenario::new()
        .hand(P0, &[WOODLAND_WANDERER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast_pool(&s, &WOODLAND_WANDERER, vec![]));
    let w = bf(&s, P0, &WOODLAND_WANDERER);
    assert_eq!(counters(&s, w), 1);
    assert!(s.has_keyword(w, Keyword::Vigilance) && s.has_keyword(w, Keyword::Trample));
}

// ----- Rulings -----

/// Ruling: putting a land onto the battlefield with Swell of Growth isn't
/// playing a land: the land drop is still available.
#[test]
fn swell_of_growth_doesnt_use_up_the_land_drop() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SWELL_OF_GROWTH, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SWELL_OF_GROWTH, vec![obj(cub)]));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = play_land(&s, P0, &ISLAND);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// The payment for a spell cast for its awaken cost (its printed
/// alternative cost, rule 702.113a), from the mana pool.
fn awaken_cost() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// The land is a 0/0 Elemental creature land with haste and `n` +1/+1
/// counters (rule 702.113a).
fn assert_awakened(s: &GameState, land: ObjectId, n: i32) {
    let c = s.characteristics(land).unwrap();
    assert!(c.is_land() && c.is_creature(), "an awakened land");
    assert!(c.subtypes.iter().any(|t| t == "Elemental"));
    assert!(s.has_keyword(land, Keyword::Haste));
    assert_eq!((s.power(land), s.toughness(land)), (Some(n), Some(n)));
}

/// Casts `card` from P0's hand for its awaken cost with these targets (the
/// land last) and resolves it.
fn cast_awakened(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(awaken_cost())
            .build(),
    ))
}

/// Earthen Arms: two +1/+1 counters on target permanent; awakened, the
/// land becomes a 4/4 (the same land may be both targets: different
/// instances of "target", rule 115.3).
#[test]
fn earthen_arms_counters_and_awakens() {
    let s = Scenario::new()
        .hand(P0, &[EARTHEN_ARMS])
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_awakened(
        &s,
        &EARTHEN_ARMS,
        vec![Target::Object(bears), Target::Object(land)],
    );
    assert_eq!(s.power(bears), Some(4));
    assert_awakened(&s, land, 4);
}

/// Void Attendant: processing makes an Eldrazi Scion.
#[test]
fn void_attendant_processes_to_make_a_scion() {
    let s = Scenario::new()
        .battlefield(P0, &[VOID_ATTENDANT])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let me = s.find_on_battlefield(P0, &VOID_ATTENDANT).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(exiled_owned_by(&s, P1)[0])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, me, 1, vec![], payment).unwrap());
    assert!(
        s.find_on_battlefield_named(P0, "Eldrazi Scion Token")
            .is_some()
    );
}
