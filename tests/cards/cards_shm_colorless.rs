//! Behaviour tests for the colorless Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

/// Revelsong Horn: "{1}, {T}, Tap an untapped creature you control: Target
/// creature gets +1/+1 until end of turn."
#[test]
fn revelsong_horn_taps_a_creature_to_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[REVELSONG_HORN, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let horn = s.find_on_battlefield(P0, &REVELSONG_HORN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, horn, "Target creature gets +1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            horn,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(giant), Some(4));
    assert!(s.object(bears).unwrap().tapped && s.object(horn).unwrap().tapped);
}

#[test]
fn revelsong_horn_needs_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[REVELSONG_HORN])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let horn = s.find_on_battlefield(P0, &REVELSONG_HORN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, horn, "Target creature gets +1/+1");
    assert!(
        activate(
            &s,
            P0,
            horn,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

/// Scrapbasket: "{1}: This creature becomes all colors until end of turn."
/// It stays an artifact, and a later color change overwrites it.
#[test]
fn scrapbasket_becomes_all_colors() {
    let s = Scenario::new()
        .hand(P1, &[CERULEAN_WISPS])
        .battlefield(P0, &[SCRAPBASKET])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let sb = s.find_on_battlefield(P0, &SCRAPBASKET).unwrap();
    assert!(s.characteristics(sb).unwrap().colors.is_empty());
    let i = ability_index(&s, sb, "becomes all colors");
    let s = resolve_top(&activate(&s, P0, sb, i, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(sb).unwrap();
    assert_eq!(c.colors.len(), 5);
    assert!(c.types.contains(&CardType::Artifact));
}

#[test]
fn scrapbasket_is_overwritten_by_a_later_color_change() {
    let s = Scenario::new()
        .hand(P0, &[CERULEAN_WISPS])
        .battlefield(P0, &[SCRAPBASKET])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sb = s.find_on_battlefield(P0, &SCRAPBASKET).unwrap();
    let i = ability_index(&s, sb, "becomes all colors");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sb,
            i,
            vec![],
            Payment::with_pool(Payment::from_pool(), vec![0]),
        )
        .unwrap_or_else(|_| panic!("activate")),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CERULEAN_WISPS,
        vec![Target::Object(sb)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(sb).unwrap().colors, vec![Color::Blue]);
}

/// Thornwatch Scarecrow: wither with a green creature, vigilance with a
/// white creature.
#[test]
fn thornwatch_scarecrow_gains_wither_and_vigilance() {
    for (others, wither, vigilance) in [
        (vec![], false, false),
        (vec![GRIZZLY_BEARS], true, false),
        (vec![ELITE_VANGUARD], false, true),
        (vec![GRIZZLY_BEARS, ELITE_VANGUARD], true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[THORNWATCH_SCARECROW])
            .battlefield(P0, &others)
            .build();
        let c = s.find_on_battlefield(P0, &THORNWATCH_SCARECROW).unwrap();
        assert_eq!(s.has_keyword(c, Keyword::Wither), wither);
        assert_eq!(s.has_keyword(c, Keyword::Vigilance), vigilance);
    }
}

/// Trip Noose: "{2}, {T}: Tap target creature."
#[test]
fn trip_noose_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIP_NOOSE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let noose = s.find_on_battlefield(P0, &TRIP_NOOSE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, noose, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            noose,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Umbral Mantle: "Equipped creature has '{3}, {Q}: This creature gets +2/+2
/// until end of turn.' Equip {0}"
#[test]
fn umbral_mantle_grants_a_pump_that_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[UMBRAL_MANTLE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mantle = s.find_on_battlefield(P0, &UMBRAL_MANTLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let eq = ability_index(&s, mantle, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mantle,
            eq,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let i = ability_index(&s, bears, "+2/+2");
    let s = activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap();
    assert!(!s.object(bears).unwrap().tapped, "{{Q}} untaps as a cost");
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

#[test]
fn umbral_mantle_needs_the_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &UMBRAL_MANTLE, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "+2/+2");
    assert!(activate(&s, P0, bears, i, vec![], Payment::from_pool()).is_err());
}

/// Watchwing Scarecrow: vigilance with a white creature, flying with a blue
/// creature.
#[test]
fn watchwing_scarecrow_gains_vigilance_and_flying() {
    for (others, vigilance, flying) in [
        (vec![], false, false),
        (vec![ELITE_VANGUARD], true, false),
        (vec![AIR_ELEMENTAL], false, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[WATCHWING_SCARECROW])
            .battlefield(P0, &others)
            .build();
        let c = s.find_on_battlefield(P0, &WATCHWING_SCARECROW).unwrap();
        assert_eq!(s.has_keyword(c, Keyword::Vigilance), vigilance);
        assert_eq!(s.has_keyword(c, Keyword::Flying), flying);
    }
}

/// Wicker Warcrawler: "Whenever this creature attacks or blocks, put a -1/-1
/// counter on it at end of combat." After combat damage.
#[test]
fn wicker_warcrawler_gets_its_counter_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[WICKER_WARCRAWLER])
        .build();
    let w = s.find_on_battlefield(P0, &WICKER_WARCRAWLER).unwrap();
    let s = hit_unblocked(&s, w);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P1).life, 14, "dealt its full 6 damage");
    assert_eq!(counters(&s, w), 0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(counters(&s, w), 1);
    assert_eq!((s.power(w), s.toughness(w)), (Some(5), Some(5)));
}

#[test]
fn wicker_warcrawler_gets_a_counter_when_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WICKER_WARCRAWLER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let w = s.find_on_battlefield(P1, &WICKER_WARCRAWLER).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, w, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(counters(&s, w), 1);
}

/// Wingrattle Scarecrow: flying with a blue creature, persist with a black
/// creature.
#[test]
fn wingrattle_scarecrow_flies_with_a_blue_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WINGRATTLE_SCARECROW, AIR_ELEMENTAL])
        .build();
    let c = s.find_on_battlefield(P0, &WINGRATTLE_SCARECROW).unwrap();
    assert!(s.has_keyword(c, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[WINGRATTLE_SCARECROW])
        .build();
    let c = s.find_on_battlefield(P0, &WINGRATTLE_SCARECROW).unwrap();
    assert!(!s.has_keyword(c, Keyword::Flying));
}

#[test]
fn wingrattle_scarecrow_persists_with_a_black_creature() {
    for (with_black, returns) in [(true, true), (false, false)] {
        let others: Vec<OracleId> = if with_black {
            vec![WALKING_CORPSE]
        } else {
            vec![]
        };
        let s = Scenario::new()
            .battlefield(P0, &[WINGRATTLE_SCARECROW])
            .battlefield(P0, &others)
            .hand(P0, &[HEROS_DOWNFALL])
            .mana(P0, ManaType::Black, 3)
            .build();
        let c = s.find_on_battlefield(P0, &WINGRATTLE_SCARECROW).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.find_on_battlefield(P0, &WINGRATTLE_SCARECROW).is_some(),
            returns
        );
    }
}

/// Blazethorn Scarecrow: haste while you control a red creature, wither while
/// you control a green creature.
#[test]
fn blazethorn_scarecrow_gains_haste_and_wither_from_colors() {
    for (others, haste, wither) in [
        (vec![], false, false),
        (vec![HILL_GIANT], true, false),
        (vec![GRIZZLY_BEARS], false, true),
        (vec![HILL_GIANT, GRIZZLY_BEARS], true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BLAZETHORN_SCARECROW])
            .battlefield(P0, &others)
            .build();
        let c = s.find_on_battlefield(P0, &BLAZETHORN_SCARECROW).unwrap();
        assert_eq!(s.has_keyword(c, Keyword::Haste), haste);
        assert_eq!(s.has_keyword(c, Keyword::Wither), wither);
    }
    // An opponent's red creature doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[BLAZETHORN_SCARECROW])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let c = s.find_on_battlefield(P0, &BLAZETHORN_SCARECROW).unwrap();
    assert!(!s.has_keyword(c, Keyword::Haste));
}

/// Blight Sickle: "Equipped creature gets +1/+0 and has wither. Equip {2}"
#[test]
fn blight_sickle_equips_for_power_and_wither() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHT_SICKLE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sickle = s.find_on_battlefield(P0, &BLIGHT_SICKLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sickle, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sickle,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Wither));
}

/// Cauldron of Souls: "{T}: Choose any number of target creatures. Each of
/// those creatures gains persist until end of turn."
#[test]
fn cauldron_of_souls_gives_persist_to_the_targets() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CAULDRON_OF_SOULS, GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN],
        )
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let cauldron = s.find_on_battlefield(P0, &CAULDRON_OF_SOULS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, cauldron, "persist");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cauldron,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters(&s, back), 1, "it persisted");
}

/// Cauldron of Souls: any number includes none.
#[test]
fn cauldron_of_souls_can_target_no_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CAULDRON_OF_SOULS])
        .build();
    let cauldron = s.find_on_battlefield(P0, &CAULDRON_OF_SOULS).unwrap();
    let i = ability_index(&s, cauldron, "persist");
    assert!(activate(&s, P0, cauldron, i, vec![], Payment::default()).is_ok());
}

/// Chainbreaker: "This creature enters with two -1/-1 counters on it.
/// {3}, {T}: Remove a -1/-1 counter from target creature."
#[test]
fn chainbreaker_enters_with_counters_and_removes_them() {
    let s = Scenario::new()
        .hand(P0, &[CHAINBREAKER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHAINBREAKER, vec![], Payment::from_pool()));
    let cb = s.find_on_battlefield(P0, &CHAINBREAKER).unwrap();
    assert_eq!(counters(&s, cb), 2);
    assert_eq!((s.power(cb), s.toughness(cb)), (Some(1), Some(1)));

    let s = Scenario::new()
        .battlefield(P0, &[CHAINBREAKER, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::MinusOneMinusOne, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cb = s.find_on_battlefield(P0, &CHAINBREAKER).unwrap();
    let bears = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, cb, "Remove a -1/-1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cb,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, bears), 1);
}

/// Elsewhere Flask: "When this artifact enters, draw a card. Sacrifice this
/// artifact: Choose a basic land type. Each land you control becomes that type
/// until end of turn."
#[test]
fn elsewhere_flask_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ELSEWHERE_FLASK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELSEWHERE_FLASK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

#[test]
fn elsewhere_flask_changes_every_land_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSEWHERE_FLASK, FOREST, MOUNTAIN])
        .battlefield(P1, &[SWAMP])
        .build();
    let flask = s.find_on_battlefield(P0, &ELSEWHERE_FLASK).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let i = ability_index(&s, flask, "Choose a basic land type");
    let s = resolve_top(&activate(&s, P0, flask, i, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Island");
    for land in [forest, mountain] {
        let c = s.characteristics(land).unwrap();
        assert!(c.has_subtype("Island") && !c.has_subtype("Forest") && !c.has_subtype("Mountain"));
    }
    assert!(
        s.characteristics(swamp).unwrap().has_subtype("Swamp"),
        "not an opponent's land"
    );
}

/// Gnarled Effigy: "{4}, {T}: Put a -1/-1 counter on target creature."
#[test]
fn gnarled_effigy_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GNARLED_EFFIGY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let e = s.find_on_battlefield(P0, &GNARLED_EFFIGY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "Put a -1/-1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, bears), 1);
}

/// Grim Poppet: "This creature enters with three -1/-1 counters on it. Remove
/// a -1/-1 counter from this creature: Put a -1/-1 counter on another target
/// creature."
#[test]
fn grim_poppet_moves_its_counters_to_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_POPPET])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIM_POPPET, vec![], Payment::from_pool()));
    let p = s.find_on_battlefield(P0, &GRIM_POPPET).unwrap();
    assert_eq!(counters(&s, p), 3);
    assert_eq!((s.power(p), s.toughness(p)), (Some(1), Some(1)));

    let s = Scenario::new()
        .battlefield(P0, &[GRIM_POPPET])
        .counters(P0, &GRIM_POPPET, CounterKind::MinusOneMinusOne, 3)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let p = s.find_on_battlefield(P0, &GRIM_POPPET).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, p, "Put a -1/-1 counter on another");
    let rm = || Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            p,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, p, i, vec![Target::Object(p)], rm()).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, p, i, vec![Target::Object(giant)], rm()).unwrap());
    assert_eq!(counters(&s, p), 2);
    assert_eq!(counters(&s, giant), 1);
    let s = resolve_top(&activate(&s, P0, p, i, vec![Target::Object(giant)], rm()).unwrap());
    assert_eq!(counters(&s, giant), 2, "the same creature again");
}

/// Heap Doll: "Sacrifice this creature: Exile target card from a graveyard."
#[test]
fn heap_doll_exiles_a_card_from_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[HEAP_DOLL])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let doll = s.find_on_battlefield(P0, &HEAP_DOLL).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, doll, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            doll,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &HEAP_DOLL).is_some());
}

/// Lockjaw Snapper: "Wither. When this creature dies, put a -1/-1 counter on
/// each creature with a -1/-1 counter on it." One new counter each.
#[test]
fn lockjaw_snapper_adds_one_counter_to_each_creature_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKJAW_SNAPPER, SHIVAN_DRAGON, MOUNTAIN])
        .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT])
        .counters(P0, &SHIVAN_DRAGON, CounterKind::MinusOneMinusOne, 1)
        .counters(P1, &AIR_ELEMENTAL, CounterKind::MinusOneMinusOne, 2)
        .hand(P0, &[SHOCK])
        .build();
    let snapper = s.find_on_battlefield(P0, &LOCKJAW_SNAPPER).unwrap();
    assert!(s.has_keyword(snapper, Keyword::Wither));
    let bears = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(snapper)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bears), 2);
    assert_eq!(counters(&s, air), 3);
    assert_eq!(counters(&s, giant), 0);
}

/// Pili-Pala: "Flying. {2}, {Q}: Add one mana of any color." A mana ability
/// that needs it to be tapped.
#[test]
fn pili_pala_untaps_for_mana_of_any_color() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PILI_PALA])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pala = s.find_on_battlefield(P0, &PILI_PALA).unwrap();
    assert!(s.has_keyword(pala, Keyword::Flying));
    let n = s.abilities_of(pala).len();
    let made = (0..n).find_map(|i| {
        activate_for_mana(&s, P0, pala, i, Payment::from_pool(), ManaType::Blue)
            .ok()
            .filter(|s| s.player(P0).mana_pool.get(ManaType::Blue) == 1)
    });
    let s2 = made.expect("one ability makes {U}");
    assert!(!s2.object(pala).unwrap().tapped, "it untapped as the cost");

    let s = Scenario::new()
        .battlefield(P0, &[PILI_PALA])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pala = s.find_on_battlefield(P0, &PILI_PALA).unwrap();
    let n = s.abilities_of(pala).len();
    assert!(
        (0..n).all(
            |i| activate_for_mana(&s, P0, pala, i, Payment::from_pool(), ManaType::Blue).is_err()
        ),
        "untapped: {{Q}} can't be paid"
    );
}

/// Rattleblaze Scarecrow: persist while you control a black creature, haste
/// while you control a red creature.
#[test]
fn rattleblaze_scarecrow_has_persist_with_a_black_creature() {
    for (with_black, returns) in [(true, true), (false, false)] {
        let others: Vec<OracleId> = if with_black {
            vec![WALKING_CORPSE]
        } else {
            vec![]
        };
        let s = Scenario::new()
            .battlefield(P0, &[RATTLEBLAZE_SCARECROW])
            .battlefield(P0, &others)
            .hand(P0, &[HEROS_DOWNFALL])
            .mana(P0, ManaType::Black, 3)
            .build();
        let scare = s.find_on_battlefield(P0, &RATTLEBLAZE_SCARECROW).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(scare)],
            Payment::from_pool(),
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.find_on_battlefield(P0, &RATTLEBLAZE_SCARECROW).is_some(),
            returns
        );
    }
}

#[test]
fn rattleblaze_scarecrow_has_haste_with_a_red_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RATTLEBLAZE_SCARECROW, HILL_GIANT])
        .build();
    let c = s.find_on_battlefield(P0, &RATTLEBLAZE_SCARECROW).unwrap();
    assert!(s.has_keyword(c, Keyword::Haste));
    let s = Scenario::new()
        .battlefield(P0, &[RATTLEBLAZE_SCARECROW])
        .build();
    let c = s.find_on_battlefield(P0, &RATTLEBLAZE_SCARECROW).unwrap();
    assert!(!s.has_keyword(c, Keyword::Haste));
}

/// Casts Painter's Servant from P0's hand and chooses `color` (0 white,
/// 1 blue, 2 black, 3 red, 4 green).
fn servant(s: &GameState, color: usize) -> GameState {
    let s = resolve_top(&cast(
        s,
        P0,
        &PAINTERS_SERVANT,
        vec![],
        Payment::from_pool(),
    ));
    option(&s, P0, color)
}

fn colors(s: &GameState, id: ObjectId) -> Vec<Color> {
    s.characteristics_arc(id).unwrap().colors.clone()
}

/// Painter's Servant: "As this creature enters, choose a color. All cards
/// that aren't on the battlefield, spells, and permanents are the chosen
/// color in addition to their other colors." Rulings: every card in every
/// zone and every permanent, whoever owns it; it adds a color rather than
/// overwriting; a colorless object is just the new color.
#[test]
fn painters_servant_adds_the_chosen_color_everywhere() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[PAINTERS_SERVANT, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB])
        .exile(P1, &[BEAR_CUB])
        .build();
    let s = servant(&s, 3);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(colors(&s, bear), vec![Color::Green, Color::Red]);
    let folio = s.find_on_battlefield(P0, &PAINTERS_SERVANT).unwrap();
    assert_eq!(colors(&s, folio), vec![Color::Red]);
    for id in [
        s.find_in_hand(P0, &BEAR_CUB).unwrap(),
        s.find_in_graveyard(P1, &BEAR_CUB).unwrap(),
        exiled(&s, &BEAR_CUB),
    ] {
        assert_eq!(colors(&s, id), vec![Color::Green, Color::Red]);
    }
}

/// Ruling: the effects of several Painter's Servants are cumulative.
#[test]
fn painters_servants_are_cumulative() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[PAINTERS_SERVANT, PAINTERS_SERVANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = servant(&s, 0);
    let s = servant(&s, 2);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(
        colors(&s, bear),
        vec![Color::Green, Color::White, Color::Black]
    );
}

/// Ruling: a spell is the chosen color too, so "whenever you cast a
/// [color] spell" sees it.
#[test]
fn painters_servant_colors_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[PAINTERS_SERVANT, BEAR_CUB])
        .build();
    let s = servant(&s, 1);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    assert_eq!(colors(&s, spell), vec![Color::Green, Color::Blue]);
}

/// Illuminated Folio: "{1}, {T}, Reveal two cards from your hand that share
/// a color: Draw a card." Rulings: a multicolored card shares a color with
/// each of its colors; colorless cards share no color.
#[test]
fn illuminated_folio_reveals_two_cards_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUMINATED_FOLIO, ISLAND])
        .hand(
            P0,
            &[SWANS_OF_BRYN_ARGOLL, SAVOR_THE_MOMENT, ILLUMINATED_FOLIO],
        )
        .library(P0, &[ISLAND; 3])
        .build();
    let folio = s.find_on_battlefield(P0, &ILLUMINATED_FOLIO).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let hand = s.player(P0).hand.clone();
    let reveal = |ids: &[ObjectId]| {
        let mut p = Payment::tap(&[island]);
        p.additional = ids.iter().map(|id| AdditionalCost::Reveal(*id)).collect();
        p
    };
    // The colorless Folio shares no color with the white-blue Swans.
    assert!(activate(&s, P0, folio, 0, vec![], reveal(&[hand[0], hand[2]])).is_err());
    // Swans (white and blue) and Savor the Moment (blue) share blue.
    let s = activate(&s, P0, folio, 0, vec![], reveal(&[hand[0], hand[1]])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Lurebound Scarecrow: "As this creature enters, choose a color. When you
/// control no permanents of the chosen color, sacrifice this creature."
/// Green chosen with Llanowar Elves out: it stays until the Elves die.
#[test]
fn lurebound_scarecrow_sacrificed_without_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[LUREBOUND_SCARECROW, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LUREBOUND_SCARECROW,
        vec![],
        Payment::from_pool(),
    ));
    assert_prompt_readable("Lurebound Scarecrow", &s);
    let s = option(&s, P0, 4); // green
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &LUREBOUND_SCARECROW).is_some());
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the state trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LUREBOUND_SCARECROW).is_none());
}
