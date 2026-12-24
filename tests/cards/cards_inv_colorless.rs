//! Behaviour tests for the Invasion (INV) artifacts.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const ALL_MANA: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

fn cards_10_creature(key: &str, cost: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(key), key, cost, &["Bear"], 2, 2)
}

fn cards_10_one(card: OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .build();
    let id = s.find_on_battlefield(P0, &card).unwrap();
    (s, id)
}

#[test]
fn lotus_guardian_flies_and_taps_for_any_color() {
    let (s, id) = cards_10_one(LOTUS_GUARDIAN);
    assert!(s.has_keyword(id, Keyword::Flying));
    for m in ALL_MANA {
        let t = activate_for_mana(&s, P0, id, 1, Payment::from_pool(), m).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(m), 1);
        assert!(t.object(id).unwrap().tapped);
    }
    assert!(activate_for_mana(&s, P0, id, 1, Payment::from_pool(), ManaType::Colorless).is_err());
}

#[test]
fn phyrexian_altar_sacrifices_a_creature_of_yours_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_ALTAR])
        .permanent(P0, cards_10_creature("test-10-mine", "{G}"))
        .permanent(P1, cards_10_creature("test-10-theirs", "{G}"))
        .build();
    let altar = s.find_on_battlefield(P0, &PHYREXIAN_ALTAR).unwrap();
    let mine = s.find_on_battlefield_named(P0, "test-10-mine").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "test-10-theirs").unwrap();
    let pay = |v| Payment {
        additional: vec![AdditionalCost::Sacrifice(v)],
        ..Payment::from_pool()
    };
    assert!(activate_for_mana(&s, P0, altar, 0, pay(theirs), ManaType::Black).is_err());
    let t = activate_for_mana(&s, P0, altar, 0, pay(mine), ManaType::Black).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(t.find_on_battlefield_named(P0, "test-10-mine").is_none());
    assert!(!t.object(altar).unwrap().tapped);
}

/// Rules 601.2c / 601.2g / 608.2b: Shock targets the creature sacrificed for
/// its {R}: it's cast, and doesn't resolve.
#[test]
fn phyrexian_altar_pays_for_a_spell_with_its_target() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_ALTAR])
        .hand(P0, &[SHOCK])
        .permanent(P0, cards_10_creature("test-10-mine", "{G}"))
        .build();
    let altar = s.find_on_battlefield(P0, &PHYREXIAN_ALTAR).unwrap();
    let mine = s.find_on_battlefield_named(P0, "test-10-mine").unwrap();
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(altar, 0, Some(ManaType::Red))
                .paying(vec![AdditionalCost::Sacrifice(mine)]),
        ],
        ..Payment::default()
    };
    let t = cast(&s, P0, &SHOCK, vec![Target::Object(mine)], payment);
    assert!(t.object(mine).is_none());
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert!(t.find_in_graveyard(P0, &SHOCK).is_some());
}

#[test]
fn phyrexian_lens_costs_a_tap_and_a_life() {
    let (s, id) = cards_10_one(PHYREXIAN_LENS);
    let t = activate_for_mana(&s, P0, id, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(t.player(P0).life, 19);
    assert!(t.object(id).unwrap().tapped);
}

#[test]
fn power_armor_counts_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[POWER_ARMOR, FOREST, FOREST, ISLAND, DRYAD_ARBOR])
        .permanent(P1, cards_10_creature("test-10-bear", "{G}"))
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let armor = s.find_on_battlefield(P0, &POWER_ARMOR).unwrap();
    let bear = s.find_on_battlefield_named(P1, "test-10-bear").unwrap();
    let s = activate(
        &s,
        P0,
        armor,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // Forest (twice, plus Dryad Arbor) and Island: two types.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.object(armor).unwrap().tapped);
}

#[test]
fn attendants_need_one_mana_and_are_sacrificed() {
    for (card, made) in [
        (
            RITHS_ATTENDANT,
            [ManaType::Red, ManaType::Green, ManaType::White],
        ),
        (
            TREVAS_ATTENDANT,
            [ManaType::Green, ManaType::White, ManaType::Blue],
        ),
    ] {
        let (s, id) = cards_10_one(card.clone());
        assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        let t = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
        assert!(t.stack.is_empty());
        for m in made {
            assert_eq!(t.player(P0).mana_pool.get(m), 1);
        }
        assert_eq!(t.player(P0).mana_pool.total(), 3);
        assert!(t.find_in_graveyard(P0, &card).is_some());
    }
}

#[test]
fn cameos_make_either_of_their_colors_only() {
    for (card, a, b, no) in [
        (
            SEASHELL_CAMEO,
            ManaType::White,
            ManaType::Blue,
            ManaType::Red,
        ),
        (
            TIGEREYE_CAMEO,
            ManaType::Green,
            ManaType::White,
            ManaType::Black,
        ),
        (
            TROLL_HORN_CAMEO,
            ManaType::Red,
            ManaType::Green,
            ManaType::Blue,
        ),
    ] {
        let (s, id) = cards_10_one(card);
        for m in [a, b] {
            let t = activate_for_mana(&s, P0, id, 0, Payment::from_pool(), m).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(m), 1);
        }
        assert!(activate_for_mana(&s, P0, id, 0, Payment::from_pool(), no).is_err());
    }
}

#[test]
fn sparring_golem_grows_for_each_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPARRING_GOLEM])
        .permanent(P1, cards_10_creature("test-10-a", "{G}"))
        .permanent(P1, cards_10_creature("test-10-b", "{G}"))
        .build();
    let golem = s.find_on_battlefield(P0, &SPARRING_GOLEM).unwrap();
    let a = s.find_on_battlefield_named(P1, "test-10-a").unwrap();
    let b = s.find_on_battlefield_named(P1, "test-10-b").unwrap();
    let s = attack(&s, P0, &[golem], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: a,
                    attacker: golem,
                },
                BlockDeclaration {
                    blocker: b,
                    attacker: golem,
                },
            ],
        )
        .build(),
    );
    let s = resolve_stack(&s);
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(4), Some(4)));
}

#[test]
fn tek_gets_each_bonus_from_its_own_land() {
    let check = |land: Option<OracleId>, pt: (i32, i32), kw: Option<Keyword>| {
        let mut cards = vec![TEK];
        cards.extend(land);
        let s = Scenario::new().battlefield(P0, &cards).build();
        let id = s.find_on_battlefield(P0, &TEK).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
        for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Trample] {
            assert_eq!(s.has_keyword(id, k), kw == Some(k), "{k:?}");
        }
    };
    check(None, (2, 2), None);
    check(Some(PLAINS), (2, 4), None);
    check(Some(ISLAND), (2, 2), Some(Keyword::Flying));
    check(Some(SWAMP), (4, 2), None);
    check(Some(MOUNTAIN), (2, 2), Some(Keyword::FirstStrike));
    check(Some(FOREST), (2, 2), Some(Keyword::Trample));
    // An opponent's lands don't count.
    let s = Scenario::new()
        .battlefield(P0, &[TEK])
        .battlefield(P1, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST])
        .build();
    let id = s.find_on_battlefield(P0, &TEK).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(!s.has_keyword(id, Keyword::Flying));
}

#[test]
fn tsabos_web_draws_and_holds_lands_with_non_mana_abilities() {
    let s = Scenario::new()
        .hand(P0, &[TSABOS_WEB])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &TSABOS_WEB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);

    // P1's lands: Keldon Necropolis has a non-mana ability, the Dig has only
    // mana abilities.
    let s = Scenario::new()
        .battlefield(P0, &[TSABOS_WEB])
        .battlefield_tapped(P1, &[KELDON_NECROPOLIS, ARCHAEOLOGICAL_DIG])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let web_held = s.find_on_battlefield(P1, &KELDON_NECROPOLIS).unwrap();
    let dig = s.find_on_battlefield(P1, &ARCHAEOLOGICAL_DIG).unwrap();
    assert!(s.object(web_held).unwrap().tapped);
    assert!(!s.object(dig).unwrap().tapped);
}

fn cards_09_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn inv_alloy_golem_is_the_color_chosen_as_it_enters() {
    let s = pool_for(Scenario::new().hand(P0, &[ALLOY_GOLEM]), P0, "{6}").build();
    let s = resolve_stack(&cast(&s, P0, &ALLOY_GOLEM, vec![], Payment::from_pool()));
    // The third color option (WUBRG order) is black.
    let s = option(&s, P0, 2);
    let golem = cards_09_on(&s, P0, &ALLOY_GOLEM);
    let chars = s.characteristics(golem).unwrap();
    assert_eq!(chars.colors, vec![Color::Black]);
    assert!(chars.has_type(CardType::Artifact));
    assert!(chars.has_type(CardType::Creature));
}

#[test]
fn inv_cameos_tap_for_either_color() {
    for (card, colors) in [
        (BLOODSTONE_CAMEO, [ManaType::Black, ManaType::Red]),
        (DRAKE_SKULL_CAMEO, [ManaType::Blue, ManaType::Black]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let cameo = cards_09_on(&s, P0, &card);
        for mana in colors {
            let t = activate_for_mana(&s, P0, cameo, 0, Payment::default(), mana).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(mana), 1);
        }
        assert!(activate_for_mana(&s, P0, cameo, 0, Payment::default(), ManaType::White).is_err());
    }
}

#[test]
fn inv_attendants_are_sacrificed_for_three_mana() {
    for (card, produced) in [
        (
            CROSISS_ATTENDANT,
            [ManaType::Blue, ManaType::Black, ManaType::Red],
        ),
        (
            DARIGAAZS_ATTENDANT,
            [ManaType::Black, ManaType::Red, ManaType::Green],
        ),
        (
            DROMARS_ATTENDANT,
            [ManaType::White, ManaType::Blue, ManaType::Black],
        ),
    ] {
        let base = Scenario::new().battlefield(P0, std::slice::from_ref(&card));
        // It needs {1}.
        let s = base.clone().build();
        let golem = cards_09_on(&s, P0, &card);
        assert!(activate(&s, P0, golem, 0, vec![], Payment::from_pool()).is_err());
        let s = pool_for(base, P0, "{1}").build();
        let golem = cards_09_on(&s, P0, &card);
        let s = activate(&s, P0, golem, 0, vec![], Payment::from_pool()).unwrap();
        assert!(s.find_on_battlefield(P0, &card).is_none());
        for mana in produced {
            assert_eq!(s.player(P0).mana_pool.get(mana), 1, "{mana:?}");
        }
    }
}

#[test]
fn inv_juntu_stakes_keeps_small_creatures_tapped() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[JUNTU_STAKES])
        .battlefield_tapped(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let elves = cards_09_on(&s, P0, &LLANOWAR_ELVES);
    let bears = cards_09_on(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(elves).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Urza's Filter: each player's multicolored spells cost {2} less, generic
/// mana only.
#[test]
fn costs_urzas_filter_reduces_multicolored_spells() {
    let can = |p: PlayerId, card: &OracleId, mana: &[(ManaType, u32)]| {
        let mut sc = Scenario::new()
            .active_player(p)
            .battlefield(P0, &[URZAS_FILTER])
            .hand(p, std::slice::from_ref(card));
        for (kind, n) in mana {
            sc = sc.mana(p, *kind, *n);
        }
        let s = sc.build();
        try_cast(&s, p, card, vec![], Payment::from_pool()).is_ok()
    };
    use ManaType::*;
    // {2}{W}{U}
    assert!(can(P0, &KANGEE_AERIE_KEEPER, &[(White, 1), (Blue, 1)]));
    assert!(can(P1, &KANGEE_AERIE_KEEPER, &[(White, 1), (Blue, 1)]));
    assert!(!can(P0, &KANGEE_AERIE_KEEPER, &[(White, 1)]));
    // Bear Cub ({1}{G}) has one color.
    assert!(!can(P0, &BEAR_CUB, &[(Green, 1)]));
}

/// Rule 702.29a: cycling is an activated ability that isn't a mana ability,
/// though it works only from the hand: Tsabo's Web holds the land.
#[test]
fn tsabos_web_holds_a_land_with_cycling() {
    let s = Scenario::new()
        .battlefield(P0, &[TSABOS_WEB])
        .battlefield_tapped(P1, &[CANYON_SLOUGH, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let tapped = |card: &OracleId| {
        let id = s.find_on_battlefield(P1, card).unwrap();
        s.object(id).unwrap().tapped
    };
    assert!(tapped(&CANYON_SLOUGH));
    assert!(!tapped(&SWAMP));
}
