//! Behaviour tests for the multicolored Commander 2015 (C15) cards, each
//! checked against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn experience(s: &GameState, player: PlayerId) -> u32 {
    s.player(player).counter(&CounterKind::experience())
}

/// The position with P0 having this many experience counters.
fn experienced(scenario: Scenario, n: u32) -> GameState {
    let mut s = scenario.build();
    s.player_mut(P0).set_counter(CounterKind::experience(), n);
    s
}

// ----- Anya, Merciless Angel -------------------------------------------------

fn anya_at(mine: i32, theirs: i32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[ANYA_MERCILESS_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P0, mine)
        .life(P1, theirs)
        .build();
    let anya = bf(&s, P0, &ANYA_MERCILESS_ANGEL);
    (s, anya)
}

/// "Less than half their starting life total": 9 of 20, not 10. Your own
/// life doesn't matter.
#[test]
fn anya_grows_when_the_opponent_is_below_half() {
    for (mine, theirs, size) in [(20, 10, 4), (3, 20, 4), (20, 9, 7), (20, 1, 7)] {
        let (s, anya) = anya_at(mine, theirs);
        assert_eq!(pt(&s, anya), (size, size), "{mine} / {theirs}");
        assert_eq!(s.has_keyword(anya, Keyword::Indestructible), size == 7);
    }
    let (s, anya) = anya_at(20, 11);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, anya), (7, 7));
}

// ----- Kalemne, Disciple of Iroas --------------------------------------------

#[test]
fn kalemne_grows_with_the_big_creatures_you_cast() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[KALEMNE_DISCIPLE_OF_IROAS])
            .hand(P0, &[SERRA_ANGEL, HILL_GIANT, LAVA_AXE, ORNITHOPTER]),
        P0,
    )
    .build();
    let kalemne = bf(&s, P0, &KALEMNE_DISCIPLE_OF_IROAS);
    assert!(s.has_keyword(kalemne, Keyword::DoubleStrike));
    assert!(s.has_keyword(kalemne, Keyword::Vigilance));
    assert_eq!(pt(&s, kalemne), (3, 3));
    // Mana value 4, and a noncreature with 5.
    let s = resolve_stack(&play(&s, P0, &HILL_GIANT, vec![]));
    let s = resolve_stack(&play(&s, P0, &LAVA_AXE, vec![Target::Player(P1)]));
    assert_eq!(experience(&s, P0), 0);
    // Mana value 5: as it's cast, before it resolves.
    let s = play(&s, P0, &SERRA_ANGEL, vec![]);
    assert_eq!(experience(&s, P0), 1);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(pt(&s, kalemne), (4, 4));
}

/// Rulings: experience counters from anywhere count, yours only.
#[test]
fn kalemne_counts_only_your_own_experience() {
    let mut s = experienced(
        Scenario::new().battlefield(P0, &[KALEMNE_DISCIPLE_OF_IROAS]),
        3,
    );
    s.player_mut(P1).set_counter(CounterKind::experience(), 5);
    assert_eq!(pt(&s, bf(&s, P0, &KALEMNE_DISCIPLE_OF_IROAS)), (6, 6));
}

// ----- Mizzix of the Izmagnus ------------------------------------------------

/// "Greater than the number of experience counters you have".
#[test]
fn mizzix_learns_from_spells_above_your_experience() {
    let base = |n| {
        experienced(
            plenty(
                Scenario::new()
                    .battlefield(P0, &[MIZZIX_OF_THE_IZMAGNUS])
                    .hand(P0, &[LIGHTNING_BOLT, DIVINATION, GRIZZLY_BEARS])
                    .unknown_library(P0, 5),
                P0,
            ),
            n,
        )
    };
    let face = vec![Target::Player(P1)];
    let s = play(&base(0), P0, &LIGHTNING_BOLT, face.clone());
    assert_eq!(experience(&s, P0), 1, "before the spell resolves");
    assert_eq!(s.player(P1).life, 20);
    // Mana value 1 against one counter; then 3.
    let s = play(&base(1), P0, &LIGHTNING_BOLT, face);
    assert_eq!((experience(&s, P0), s.player(P1).life), (1, 17));
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(experience(&s, P0), 2);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(experience(&s, P0), 2, "not a creature spell");
}

/// Rulings: the reduction takes only generic mana, X included, and applies
/// to flashback costs.
#[test]
fn mizzix_makes_instants_and_sorceries_cheaper() {
    let base = |n, pool| {
        let s = Scenario::new()
            .battlefield(P0, &[MIZZIX_OF_THE_IZMAGNUS])
            .hand(P0, &[LAVA_AXE, BLAZE, HILL_GIANT])
            .graveyard(P0, &[FIREBOLT]);
        experienced(pool_for(s, P0, pool), n)
    };
    let face = vec![Target::Player(P1)];
    let from_pool = Payment::from_pool;
    // Lava Axe {4}{R}, two counters.
    let s = base(2, "{2}{R}");
    try_cast(&s, P0, &LAVA_AXE, face.clone(), from_pool()).unwrap();
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], from_pool()).is_err());
    let s = base(1, "{2}{R}");
    assert!(try_cast(&s, P0, &LAVA_AXE, face.clone(), from_pool()).is_err());
    // Nine counters don't pay for {R}.
    let s = base(9, "{1}");
    assert!(try_cast(&s, P0, &LAVA_AXE, face.clone(), from_pool()).is_err());
    // Blaze {X}{R}: with one counter, X = 5 for {4}{R}.
    let s = base(1, "{4}{R}");
    let s = cast_x(&s, P0, &BLAZE, face.clone(), 5, from_pool());
    assert_eq!(resolve_stack(&s).player(P1).life, 15);
    // Firebolt's flashback {4}{R}.
    let s = base(3, "{1}{R}");
    let firebolt = s.find_in_graveyard(P0, &FIREBOLT).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(&s, P0, firebolt, face, flashback).unwrap();
}

// ----- Meren of Clan Nel Toth ------------------------------------------------

#[test]
fn meren_learns_from_your_other_creatures_deaths() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MEREN_OF_CLAN_NEL_TOTH, GRIZZLY_BEARS, LLANOWAR_ELVES])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT, WRATH_OF_GOD]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bolted = play(&s, P0, &LIGHTNING_BOLT, vec![obj(giant)]);
    assert!(bolted.stack.is_empty(), "an opponent's creature");
    // Ruling: leaving at the same time, Meren sees each of the others die.
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(experience(&resolve_stack(&s), P0), 2);
}

/// Mana value at most the number of counters: onto the battlefield; greater:
/// into your hand.
#[test]
fn meren_returns_a_creature_card_each_of_your_end_steps() {
    let base = |n| {
        let s = experienced(
            Scenario::new()
                .battlefield(P0, &[MEREN_OF_CLAN_NEL_TOTH])
                .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
                .graveyard(P1, &[HILL_GIANT]),
            n,
        );
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        assert_eq!((s.turn.active_player, s.turn.step), (P0, Step::End));
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        for bad in [
            s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap(),
            s.find_in_graveyard(P1, &HILL_GIANT).unwrap(),
        ] {
            let action = GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bad)],
            };
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
        resolve_top(&choose_targets(&s, P0, vec![obj(bears)]))
    };
    let s = base(1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = base(2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Ruling: "If a creature card in your graveyard has {X} in its mana cost, X
/// is 0."
#[test]
fn meren_reads_x_as_zero() {
    let s = experienced(
        Scenario::new()
            .battlefield(P0, &[MEREN_OF_CLAN_NEL_TOTH])
            .graveyard(P0, &[STONECOIL_SERPENT]),
        0,
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let serpent = s.find_in_graveyard(P0, &STONECOIL_SERPENT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(serpent)]));
    // Onto the battlefield, where a 0/0 dies.
    assert!(s.player(P0).hand.is_empty());
    assert!(s.find_in_graveyard(P0, &STONECOIL_SERPENT).is_some());
    assert_ne!(s.find_in_graveyard(P0, &STONECOIL_SERPENT), Some(serpent));
}

// ----- Mazirek, Kraul Death Priest -------------------------------------------

fn mazirek() -> GameState {
    plenty(
        plenty(
            Scenario::new()
                .battlefield(
                    P0,
                    &[
                        MAZIREK_KRAUL_DEATH_PRIEST,
                        GRIZZLY_BEARS,
                        VISCERA_SEER,
                        TERRAMORPHIC_EXPANSE,
                    ],
                )
                .battlefield(P1, &[HILL_GIANT, TERRAMORPHIC_EXPANSE])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5),
            P0,
        ),
        P1,
    )
    .build()
}

/// Any permanent, any player; the counters come first (a ruling); only on
/// creatures you control.
#[test]
fn mazirek_puts_counters_for_each_sacrifice() {
    let s = mazirek();
    let priest = bf(&s, P0, &MAZIREK_KRAUL_DEATH_PRIEST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(&s, P0, &TERRAMORPHIC_EXPANSE, "Search", vec![]).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!((plus_ones(&s, priest), plus_ones(&s, bears)), (1, 1));
    assert_eq!(plus_ones(&s, giant), 0);
    let s = act(&s, GameAction::pass(P0));
    let s = use_ability(&s, P1, &TERRAMORPHIC_EXPANSE, "Search", vec![]).unwrap();
    assert_eq!(plus_ones(&resolve_top(&s), priest), 2);
}

/// "Another permanent": not when Mazirek itself is sacrificed, and dying
/// isn't being sacrificed.
#[test]
fn mazirek_doesnt_count_itself() {
    let s = mazirek();
    let priest = bf(&s, P0, &MAZIREK_KRAUL_DEATH_PRIEST);
    let seer = bf(&s, P0, &VISCERA_SEER);
    let i = ability_index(&s, seer, "Sacrifice a creature");
    let s = activate(&s, P0, seer, i, vec![], sacrificing(priest)).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MAZIREK_KRAUL_DEATH_PRIEST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bears)]);
    assert!(s.stack.is_empty());
}

// ----- Ezuri, Claw of Progress -----------------------------------------------

#[test]
fn ezuri_learns_from_small_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EZURI_CLAW_OF_PROGRESS])
            .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, RAISE_THE_ALARM]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &HILL_GIANT, vec![]));
    assert_eq!(experience(&s, P0), 0);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(experience(&s, P0), 1);
    let s = resolve_stack(&play(&s, P0, &RAISE_THE_ALARM, vec![]));
    assert_eq!(experience(&s, P0), 3);
}

/// "Another target creature you control"; the number is counted as it
/// resolves.
#[test]
fn ezuri_puts_your_experience_on_another_creature() {
    let s = experienced(
        Scenario::new()
            .battlefield(P0, &[EZURI_CLAW_OF_PROGRESS, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        3,
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    for bad in [
        bf(&s, P0, &EZURI_CLAW_OF_PROGRESS),
        bf(&s, P1, &GRIZZLY_BEARS),
    ] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(bad)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let giant = bf(&s, P0, &HILL_GIANT);
    let mut s = choose_targets(&s, P0, vec![obj(giant)]);
    s.player_mut(P0).set_counter(CounterKind::experience(), 4);
    assert_eq!(plus_ones(&resolve_top(&s), giant), 4);
}

// ----- Kaseto, Orochi Archmage -----------------------------------------------

#[test]
fn kaseto_makes_creatures_unblockable_and_snakes_bigger() {
    let s = Scenario::new()
        .battlefield(P0, &[KASETO_OROCHI_ARCHMAGE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let kaseto = bf(&s, P0, &KASETO_OROCHI_ARCHMAGE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let text = "can't be blocked";
    let mut s = s;
    for target in [kaseto, giant] {
        let used = use_ability(&s, P0, &KASETO_OROCHI_ARCHMAGE, text, vec![obj(target)]);
        s = resolve_top(&used.unwrap());
    }
    assert_eq!(pt(&s, kaseto), (4, 4), "a Snake");
    assert_eq!(pt(&s, giant), (3, 3));
    assert!(s.cant_be_blocked(kaseto) && s.cant_be_blocked(giant));
}

// ----- Arjun, the Shifting Flame ---------------------------------------------

/// The hand goes under the library, then as many are drawn, before the spell
/// resolves (a ruling).
#[test]
fn arjun_trades_your_hand_for_as_many_cards() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ARJUN_THE_SHIFTING_FLAME])
            .hand(P0, &[LIGHTNING_BOLT, FOREST, ISLAND])
            .library(P0, &[SERRA_ANGEL, HILL_GIANT, CRAW_WURM]),
        P0,
    )
    .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = resolve_top(&s);
    // "In any order": the player orders them.
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![island, forest]),
        None => panic!("the order is the player's"),
    };
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!((s.stack.len(), s.player(P1).life), (1, 20));
}

/// With no cards in hand, none are drawn.
#[test]
fn arjun_with_an_empty_hand_draws_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[ARJUN_THE_SHIFTING_FLAME])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[SERRA_ANGEL])
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(resolve_stack(&s).player(P1).life, 17);
}

// ----- Karlov of the Ghost Council -------------------------------------------

/// Ruling: "The ability triggers just once for each life-gaining event".
#[test]
fn karlov_gets_two_counters_each_time_you_gain_life() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[KARLOV_OF_THE_GHOST_COUNCIL, SOUL_WARDEN])
            .hand(P0, &[ANGELS_MERCY, RAISE_THE_ALARM]),
        P0,
    )
    .build();
    let karlov = bf(&s, P0, &KARLOV_OF_THE_GHOST_COUNCIL);
    let s = resolve_stack(&play(&s, P0, &ANGELS_MERCY, vec![]));
    assert_eq!((s.player(P0).life, plus_ones(&s, karlov)), (27, 2));
    let s = resolve_stack(&play(&s, P0, &RAISE_THE_ALARM, vec![]));
    assert_eq!((s.player(P0).life, plus_ones(&s, karlov)), (29, 6));
}

#[test]
fn karlov_exiles_a_creature_for_six_counters() {
    let base = |n| {
        plenty(
            Scenario::new()
                .battlefield(P0, &[KARLOV_OF_THE_GHOST_COUNCIL])
                .battlefield(P1, &[SERRA_ANGEL])
                .counters(
                    P0,
                    &KARLOV_OF_THE_GHOST_COUNCIL,
                    CounterKind::PlusOnePlusOne,
                    n,
                ),
            P0,
        )
        .build()
    };
    let exile = |s: &GameState| {
        let angel = bf(s, P1, &SERRA_ANGEL);
        use_ability(
            s,
            P0,
            &KARLOV_OF_THE_GHOST_COUNCIL,
            "Remove six",
            vec![obj(angel)],
        )
    };
    assert!(exile(&base(5)).is_err());
    let s = exile(&base(7)).unwrap();
    let karlov = bf(&s, P0, &KARLOV_OF_THE_GHOST_COUNCIL);
    assert_eq!(plus_ones(&s, karlov), 1);
    exiled(&resolve_top(&s), &SERRA_ANGEL);
}

// ----- Daxos the Returned ----------------------------------------------------

/// Rulings: the Spirit's size follows your counters; its entering isn't
/// casting, but constellation sees an enchantment enter.
#[test]
fn daxos_makes_spirits_as_big_as_your_experience() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DAXOS_THE_RETURNED, DAXOSS_TORMENT])
            .hand(P0, &[GLORIOUS_ANTHEM, HARDENED_SCALES, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(experience(&s, P0), 0);
    let s = resolve_stack(&play(&s, P0, &HARDENED_SCALES, vec![]));
    assert_eq!(experience(&s, P0), 1);
    let s = use_ability(&s, P0, &DAXOS_THE_RETURNED, "Create", vec![]).unwrap();
    let s = resolve_top(&s);
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(s.stack.len(), 1, "Daxos's Torment's constellation");
    let s = resolve_stack(&s);
    assert_eq!(experience(&s, P0), 1);
    assert_eq!(pt(&s, spirit), (1, 1));
    let types = s.characteristics(spirit).unwrap();
    assert!(types.types.contains(&CardType::Enchantment));
    assert!(types.is_creature());
    // Glorious Anthem: cast (another counter), then +1/+1.
    let s = play(&s, P0, &GLORIOUS_ANTHEM, vec![]);
    assert_eq!(pt(&s, spirit), (2, 2));
    assert_eq!(pt(&resolve_stack(&s), spirit), (3, 3));
}

/// With no experience counters it's a 0/0 and dies.
#[test]
fn daxoss_spirit_dies_without_experience() {
    let s = Scenario::new()
        .battlefield(P0, &[DAXOS_THE_RETURNED])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = use_ability(&s, P0, &DAXOS_THE_RETURNED, "Create", vec![]).unwrap();
    assert_eq!(resolve_top(&s).permanents_controlled_by(P0).len(), 1);
}
