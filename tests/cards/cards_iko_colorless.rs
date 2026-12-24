//! Behaviour tests for the colorless Ikoria: Lair of Behemoths (IKO) cards and its lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cycle(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "ycling");
    let s = activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    settle(&s)
}

/// Adaptive Shimmerer: flash; enters with three +1/+1 counters.
#[test]
fn adaptive_shimmerer_has_flash_and_three_counters() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[ADAPTIVE_SHIMMERER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ADAPTIVE_SHIMMERER,
        vec![],
        Payment::from_pool(),
    ));
    let a = s.find_on_battlefield(P0, &ADAPTIVE_SHIMMERER).unwrap();
    assert_eq!((s.power(a), s.toughness(a)), (Some(3), Some(3)));
    assert!(s.has_keyword(a, Keyword::Flash));
}

/// Farfinder: vigilance; may fetch a basic land into your hand.
#[test]
fn farfinder_fetches_a_basic_land() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[FARFINDER])
            .library(P0, &[SHOCK, FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let s = settle(&cast(&s, P0, &FARFINDER, vec![], Payment::from_pool()));
    let f = s.find_on_battlefield(P0, &FARFINDER).unwrap();
    assert!(s.has_keyword(f, Keyword::Vigilance));
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, &SHOCK).unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a basic land"
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = setup();
    let s = settle(&cast(&s, P0, &FARFINDER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// The five Crystals tap for their three colors and cycle for {2}.
#[test]
fn crystals_tap_for_their_colors() {
    let crystals: [(OracleId, [ManaType; 3]); 5] = [
        (
            INDATHA_CRYSTAL,
            [ManaType::White, ManaType::Black, ManaType::Green],
        ),
        (
            KETRIA_CRYSTAL,
            [ManaType::Green, ManaType::Blue, ManaType::Red],
        ),
        (
            RAUGRIN_CRYSTAL,
            [ManaType::Blue, ManaType::Red, ManaType::White],
        ),
        (
            SAVAI_CRYSTAL,
            [ManaType::Red, ManaType::White, ManaType::Black],
        ),
        (
            ZAGOTH_CRYSTAL,
            [ManaType::Black, ManaType::Green, ManaType::Blue],
        ),
    ];
    for (card, colors) in crystals {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let c = s.find_on_battlefield(P0, &card).unwrap();
        for color in colors {
            let t = activate_for_mana(&s, P0, c, 0, Payment::default(), color).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(color), 1);
        }
        let other = [
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ]
        .into_iter()
        .find(|m| !colors.contains(m))
        .unwrap();
        assert!(activate_for_mana(&s, P0, c, 0, Payment::default(), other).is_err());

        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        assert!(cycle(&s, &card).find_in_hand(P0, &FOREST).is_some());
    }
}

/// Sleeper Dart: draws when it enters; sacrifices to keep a creature tapped.
#[test]
fn sleeper_dart_draws_and_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SLEEPER_DART])
        .library(P0, &[FOREST, SHOCK, SHOCK, SHOCK])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &SLEEPER_DART, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let dart = s.find_on_battlefield(P0, &SLEEPER_DART).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, dart, "doesn't untap");
    let mut s = s;
    s.object_mut(bears).unwrap().tapped = true;
    s.object_mut(dart).unwrap().summoning_sick = false;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dart,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SLEEPER_DART).is_none());
    // P1's next untap step leaves it tapped; the one after untaps it.
    let s = advance_until(&s, |n| n.turn.number == 2 && n.turn.step == Step::Upkeep);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |n| n.turn.number == 4 && n.turn.step == Step::Upkeep);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
}

/// Springjaw Trap: flash; sacrifice for 3 damage.
#[test]
fn springjaw_trap_deals_three_damage() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[SPRINGJAW_TRAP])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPRINGJAW_TRAP, vec![], Payment::from_pool()));
    let trap = s.find_on_battlefield(P0, &SPRINGJAW_TRAP).unwrap();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 4);
    s.object_mut(trap).unwrap().summoning_sick = false;
    let i = ability_index(&s, trap, "3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            trap,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P0, &SPRINGJAW_TRAP).is_none());
}

/// Bonders' Enclave: colorless mana; draws only with a creature of power 4 or more.
#[test]
fn bonders_enclave_draws_with_a_big_creature() {
    let setup = |creature: OracleId| {
        Scenario::new()
            .battlefield(P0, &[BONDERS_ENCLAVE, creature])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup(SERRA_ANGEL);
    let e = s.find_on_battlefield(P0, &BONDERS_ENCLAVE).unwrap();
    let i = ability_index(&s, e, "Draw a card");
    let drawn = resolve_top(&activate(&s, P0, e, i, vec![], Payment::from_pool()).unwrap());
    assert!(drawn.find_in_hand(P0, &FOREST).is_some());

    let s = setup(GRIZZLY_BEARS);
    let e = s.find_on_battlefield(P0, &BONDERS_ENCLAVE).unwrap();
    assert!(activate(&s, P0, e, i, vec![], Payment::from_pool()).is_err());

    let mana = activate_for_mana(&s, P0, e, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 4);
}

/// The Triomes enter tapped, tap for three colors, have three land types and cycle for {3}.
#[test]
fn triomes_are_tri_lands() {
    let triomes: [(OracleId, [&str; 3], [ManaType; 3]); 5] = [
        (
            INDATHA_TRIOME,
            ["Plains", "Swamp", "Forest"],
            [ManaType::White, ManaType::Black, ManaType::Green],
        ),
        (
            KETRIA_TRIOME,
            ["Forest", "Island", "Mountain"],
            [ManaType::Green, ManaType::Blue, ManaType::Red],
        ),
        (
            RAUGRIN_TRIOME,
            ["Island", "Mountain", "Plains"],
            [ManaType::Blue, ManaType::Red, ManaType::White],
        ),
        (
            SAVAI_TRIOME,
            ["Mountain", "Plains", "Swamp"],
            [ManaType::Red, ManaType::White, ManaType::Black],
        ),
        (
            ZAGOTH_TRIOME,
            ["Swamp", "Forest", "Island"],
            [ManaType::Black, ManaType::Green, ManaType::Blue],
        ),
    ];
    for (card, types, colors) in triomes {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_land(&s, P0, &card);
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped, "enters tapped");
        let c = s.characteristics(land).unwrap();
        for t in types {
            assert!(c.has_subtype(t), "{t}");
        }

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        for color in colors {
            let t = activate_for_mana(&s, P0, land, 0, Payment::default(), color).unwrap();
            assert_eq!(t.player(P0).mana_pool.get(color), 1);
        }

        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[SHOCK])
            .mana(P0, ManaType::Colorless, 3)
            .build();
        assert!(cycle(&s, &card).find_in_hand(P0, &SHOCK).is_some());
    }
}

/// Crystalline Giant: a counter of a kind it doesn't have, at random; with
/// all nine keyword kinds already, it can only be +1/+1.
#[test]
fn crystalline_giant_gets_a_kind_it_doesnt_have() {
    let mut sc = Scenario::new()
        .battlefield(P0, &[CRYSTALLINE_GIANT])
        .step(Step::PrecombatMain);
    for k in [
        "flying",
        "first strike",
        "deathtouch",
        "hexproof",
        "lifelink",
        "menace",
        "reach",
        "trample",
        "vigilance",
    ] {
        sc = sc.counters(P0, &CRYSTALLINE_GIANT, CounterKind::Named(k.into()), 1);
    }
    let s = sc.build();
    let giant = s.find_on_battlefield(P0, &CRYSTALLINE_GIANT).unwrap();
    let mut s = advance_until(&s, |s| !s.stack.is_empty());
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.power(giant), Some(4), "+1/+1, the only kind left");
}

/// The Ozolith: counters of a creature that leaves go on it; "you may move
/// all counters from The Ozolith onto target creature".
#[test]
fn the_ozolith_collects_and_moves_all_counters() {
    let doom = CardDefinition::sorcery(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[THE_OZOLITH, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("flying".into()), 1)
        .card_in_hand(P0, doom)
        .build();
    let ozolith = s.find_on_battlefield(P0, &THE_OZOLITH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let mut s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    let o = s.object(ozolith).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 2);
    assert_eq!(o.counter(&CounterKind::Named("flying".into())), 1);
    // Beginning of combat: move them all onto the Cub.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    });
    let mut s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    assert_eq!(s.power(cub), Some(4), "2/2 with two +1/+1 counters");
    assert!(s.has_keyword(cub, Keyword::Flying));
    assert_eq!(s.object(ozolith).unwrap().counters.values().sum::<u32>(), 0);
}

/// Mysterious Egg has no mutate: whatever mutates onto it hatches it.
#[test]
fn mysterious_egg_grows_when_mutated_onto() {
    let (s, id) = mutate_onto_bear(Scenario::new(), &GLOWSTONE_RECLUSE, &MYSTERIOUS_EGG, true);
    let s = settle(&s);
    // 2/3, two counters of its own and the Egg's one.
    assert_eq!(pt(&s, id), (5, 6));
    let (s, id) = mutate_onto_bear(Scenario::new(), &MAJESTIC_AURICORN, &MYSTERIOUS_EGG, false);
    let s = settle(&s);
    assert_eq!(pt(&s, id), (1, 3), "still the Egg");
}
