//! Commander 2021 (C21): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Commander's Insight -----------------------------------------------------------------

/// Commander's Insight: the target player draws X cards; nobody has cast a
/// commander (rule 903.3), so no more.
#[test]
fn commanders_insight_draws_x() {
    for x in [0, 3] {
        let s = plenty(
            Scenario::new()
                .hand(P0, &[COMMANDERS_INSIGHT])
                .unknown_library(P1, 5),
            P0,
        )
        .build();
        let at = vec![Target::Player(P1)];
        let s = cast_x(&s, P0, &COMMANDERS_INSIGHT, at, x, Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!(s.player(P1).hand.len(), x as usize);
        assert!(s.player(P0).hand.is_empty());
    }
}

// ----- Inspiring Refrain -------------------------------------------------------------------

/// Inspiring Refrain: two cards, then it's exiled with three time counters,
/// suspended, and cast again for free three upkeeps later.
#[test]
fn inspiring_refrain_comes_back() {
    let time = CounterKind::Named("time".into());
    let s = plenty(
        Scenario::new()
            .hand(P0, &[INSPIRING_REFRAIN])
            .unknown_library(P0, 20)
            .unknown_library(P1, 20),
        P0,
    )
    .build();
    let s = play(&s, P0, &INSPIRING_REFRAIN, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    let card = exiled(&s, &INSPIRING_REFRAIN);
    assert_eq!(s.object(card).unwrap().counter(&time), 3);
    let s = to_upkeep_trigger(&s);
    let s = resolve_top(&s);
    assert_eq!(s.object(card).unwrap().counter(&time), 2);
    // Two upkeeps later the last one goes: cast free, or left in exile.
    let next = |s: &GameState| {
        let turn = s.turn.number;
        to_upkeep_trigger(&advance_until(s, |s| s.turn.number > turn))
    };
    let s = resolve_top(&next(&s));
    assert_eq!(s.object(card).unwrap().counter(&time), 1);
    let s = resolve_stack(&next(&s));
    let hand = s.player(P0).hand.len();
    let declined = option(&s, P0, 0);
    assert_eq!(declined.object(card).unwrap().counter(&time), 0);
    assert_eq!(declined.player(P0).hand.len(), hand);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
    let again = exiled(&s, &INSPIRING_REFRAIN);
    assert_eq!(s.object(again).unwrap().counter(&time), 3);
}

/// Suspend 3—{2}{U}: exiled from hand with three time counters.
#[test]
fn inspiring_refrain_suspends() {
    let s = pool_for(Scenario::new().hand(P0, &[INSPIRING_REFRAIN]), P0, "{2}{U}").build();
    let card = s.find_in_hand(P0, &INSPIRING_REFRAIN).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &INSPIRING_REFRAIN);
    let time = CounterKind::Named("time".into());
    assert_eq!(s.object(card).unwrap().counter(&time), 3);
    assert!(s.player(P0).mana_pool.units.is_empty());
}

// ----- Muse Vortex -------------------------------------------------------------------------

/// Muse Vortex: one instant or sorcery among the exiled cards is cast free,
/// the ones not cast go to hand, the rest to the bottom.
#[test]
fn muse_vortex_casts_one_and_keeps_the_other_spells() {
    let s = plenty(
        Scenario::new().hand(P0, &[MUSE_VORTEX]).library(
            P0,
            &[
                SHOCK,
                DIVINATION,
                GRIZZLY_BEARS,
                FOREST,
                SWAMP,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        ),
        P0,
    )
    .build();
    let s = cast_x(&s, P0, &MUSE_VORTEX, vec![], 4, Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 4);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(
        cast_from(&s, P0, bears, vec![], free()).is_err(),
        "a creature"
    );
    let shock = exiled(&s, &SHOCK);
    let cast = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    assert!(cast.pending.is_none(), "only one");
    assert_eq!(cast.stack.len(), 1);
    assert!(cast.find_in_hand(P0, &DIVINATION).is_some());
    assert_eq!(cast.player(P0).hand.len(), 1);
    assert!(cast.exile.is_empty());
    assert_eq!(cast.player(P0).library.len(), 6);
    assert_eq!(resolve_stack(&cast).player(P1).life, 18);
    // Casting none: both go to hand.
    let none = option(&s, P0, 0);
    assert!(none.find_in_hand(P0, &SHOCK).is_some());
    assert!(none.find_in_hand(P0, &DIVINATION).is_some());
    let library = &none.player(P0).library;
    assert_eq!(library.len(), 6);
    let bottom = &library[4..];
    let find = |card: &OracleId| find_in_library(&none, P0, card).unwrap();
    assert!(bottom.contains(&find(&GRIZZLY_BEARS)) && bottom.contains(&find(&FOREST)));
}

/// A spell of mana value over X can't be cast, and still goes to hand; with
/// X = 0 nothing is exiled.
#[test]
fn muse_vortex_limits_mana_value_to_x() {
    let game = |x| {
        let s = plenty(
            Scenario::new()
                .hand(P0, &[MUSE_VORTEX])
                .library(P0, &[DIVINATION, FOREST, ISLAND]),
            P0,
        )
        .build();
        resolve_top(&cast_x(
            &s,
            P0,
            &MUSE_VORTEX,
            vec![],
            x,
            Payment::from_pool(),
        ))
    };
    let s = game(2);
    let s = if s.pending.is_some() {
        let divination = exiled(&s, &DIVINATION);
        assert!(cast_from(&s, P0, divination, vec![], free()).is_err());
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &DIVINATION).is_some());
    let s = game(0);
    assert!(s.pending.is_none() && s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Octavia, Living Thesis --------------------------------------------------------------

/// Octavia costs {8} less with eight instant and/or sorcery cards in your
/// graveyard, not with seven and a creature card.
#[test]
fn octavia_is_cheap_with_eight_spells_in_the_graveyard() {
    let try_with = |last: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[OCTAVIA_LIVING_THESIS])
            .graveyard(
                P0,
                &[
                    SHOCK, SHOCK, SHOCK, SHOCK, DIVINATION, DIVINATION, DIVINATION,
                ],
            )
            .graveyard(P0, &[last])
            .mana(P0, ManaType::Blue, 2)
            .build();
        try_cast(&s, P0, &OCTAVIA_LIVING_THESIS, vec![], Payment::from_pool())
    };
    assert!(try_with(SHOCK).is_ok());
    assert!(try_with(GRIZZLY_BEARS).is_err());
}

/// Magecraft: any target creature, an opponent's too, is 8/8 until end of
/// turn; counters still apply (613.4c). Casting a creature doesn't trigger.
#[test]
fn octavia_makes_any_creature_eight_eight() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[OCTAVIA_LIVING_THESIS])
            .battlefield(P1, &[BEAR_CUB])
            .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[SHOCK, GRIZZLY_BEARS])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(creature.pending.is_none() && creature.stack.len() == 1);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, bear), (9, 9));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bear), (3, 3));
}

/// Ward {8}.
#[test]
fn octavia_has_ward_eight() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OCTAVIA_LIVING_THESIS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 10)
        .build();
    let octavia = bf(&s, P0, &OCTAVIA_LIVING_THESIS);
    let murder = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(octavia)],
        Payment::from_pool(),
    );
    let s = resolve_top(&murder);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &OCTAVIA_LIVING_THESIS).is_some());
}

// ----- Perplexing Test ---------------------------------------------------------------------

/// Perplexing Test: one mode returns creature tokens (which cease to exist),
/// the other nontoken creatures; everyone's either way.
#[test]
fn perplexing_test_returns_tokens_or_nontokens() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SOL_RING])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[RAISE_THE_ALARM, PERPLEXING_TEST]),
        P0,
    )
    .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldiers = |s: &GameState| {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Soldier Token")
            .count()
    };
    assert_eq!(soldiers(&s), 2);
    let with = |mode| {
        let paid = Payment::from_pool();
        resolve_top(&cast_mode(
            &s,
            P0,
            &PERPLEXING_TEST,
            vec![],
            paid,
            Some(mode),
        ))
    };
    let tokens = with(0);
    assert_eq!(soldiers(&tokens), 0);
    assert!(tokens.player(P0).hand.is_empty(), "they cease to exist");
    assert!(tokens.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(tokens.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let cards = with(1);
    assert_eq!(soldiers(&cards), 2);
    assert!(cards.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(cards.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(cards.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Spawning Kraken ---------------------------------------------------------------------

/// Spawning Kraken: its own combat damage to a player, and that of any of
/// the four types you control, makes a 9/9 blue Kraken; a Bear's doesn't.
#[test]
fn spawning_kraken_makes_krakens() {
    let hit = |attacker: Option<&str>| {
        let mut s = Scenario::new().battlefield(P0, &[SPAWNING_KRAKEN]);
        if let Some(t) = attacker {
            let name = "Test Attacker";
            s = s.permanent(
                P0,
                CardDefinition::creature(OracleId::new("test-attacker"), name, "{1}", &[t], 2, 2),
            );
        }
        let s = s.build();
        let id = match attacker {
            Some(_) => s.find_on_battlefield_named(P0, "Test Attacker").unwrap(),
            None => bf(&s, P0, &SPAWNING_KRAKEN),
        };
        resolve_stack(&hit_unblocked(&s, id))
    };
    for yes in [None, Some("Leviathan"), Some("Octopus"), Some("Serpent")] {
        let s = hit(yes);
        let kraken = s.find_on_battlefield_named(P0, "Kraken Token").unwrap();
        assert_eq!(pt(&s, kraken), (9, 9));
    }
    assert_eq!(
        hit(Some("Bear")).find_on_battlefield_named(P0, "Kraken Token"),
        None
    );
}

// ----- Theoretical Duplication -------------------------------------------------------------

/// Theoretical Duplication: each nontoken creature an opponent controls that
/// enters this turn is copied for you; not a token, nor your own, nor one
/// next turn.
#[test]
fn theoretical_duplication_copies_opponents_creatures_this_turn() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P0, &[THEORETICAL_DUPLICATION])
                .hand(P1, &[BEAR_CUB, GRIZZLY_BEARS, SERRA_ANGEL, RAISE_THE_ALARM]),
            P0,
        ),
        P1,
    )
    .build();
    let s = play(
        &act(&s, GameAction::pass(P1)),
        P0,
        &THEORETICAL_DUPLICATION,
        vec![],
    );
    let s = [BEAR_CUB, GRIZZLY_BEARS, RAISE_THE_ALARM]
        .iter()
        .fold(s, |s, card| resolve_stack(&play(&s, P1, card, vec![])));
    let mine = s.permanents_controlled_by(P0);
    assert_eq!(mine.len(), 2, "two creatures, no Soldiers");
    let copy = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(copy).unwrap().card.is_token);
    assert_eq!(s.permanents_controlled_by(P1).len(), 4);
}

/// Your own creatures aren't copied, and the effect ends with the turn.
#[test]
fn theoretical_duplication_ends_with_the_turn() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[THEORETICAL_DUPLICATION, GRIZZLY_BEARS])
            .hand(P1, &[BEAR_CUB])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let s = play(&s, P0, &THEORETICAL_DUPLICATION, vec![]);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P1).add_to(&s);
    let s = resolve_stack(&play(&s, P1, &BEAR_CUB, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Replication Technique: any permanent you control, not the opponent's;
/// demonstrated, each player copies a permanent of their own.
#[test]
fn replication_technique_copies_for_both() {
    let s = pool_for(Scenario::new(), P0, "{4}{U}")
        .hand(P0, &[REPLICATION_TECHNIQUE])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let named = |s: &GameState, p, name: &str| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == name)
            .count()
    };
    let ring = Target::Object(bf(&s, P0, &SOL_RING));
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &REPLICATION_TECHNIQUE, vec![giant], pool()).is_err());
    let s = play(&s, P0, &REPLICATION_TECHNIQUE, vec![ring]);
    let alone = resolve_stack(&option(&s, P0, 0));
    assert_eq!(named(&alone, P0, "Sol Ring"), 2);
    assert_eq!(named(&alone, P1, "Hill Giant"), 1);
    let s = choose_targets(&option(&s, P0, 1), P0, vec![bears]);
    let theirs = GameAction::ChooseTargets {
        player: P1,
        targets: vec![bears],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err(), "not theirs");
    let s = resolve_stack(&choose_targets(&s, P1, vec![giant]));
    assert_eq!(named(&s, P0, "Sol Ring"), 2);
    assert_eq!(named(&s, P0, "Grizzly Bears"), 2);
    assert_eq!(named(&s, P1, "Hill Giant"), 2);
}

/// Theoretical Duplication: a creature that's gone by then is copied as it
/// last existed (rule 608.2h).
#[test]
fn theoretical_duplication_copies_a_creature_already_gone() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P0, &[THEORETICAL_DUPLICATION])
                .hand(P1, &[BEAR_CUB, SHOCK]),
            P0,
        ),
        P1,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &THEORETICAL_DUPLICATION, vec![]);
    let s = play(&s, P1, &BEAR_CUB, vec![]);
    assert_eq!(s.stack.len(), 1);
    let cub = Target::Object(bf(&s, P1, &BEAR_CUB));
    let s = play(&s, P1, &SHOCK, vec![cub]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Commander's Insight: were every spell a commander, one more for each the
/// target player has cast from the command zone.
#[test]
fn commanders_insight_counts_the_target_players_casts() {
    let s = plenty(Scenario::new(), P0)
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, test_commander())
        .card_in_hand(P0, with_commanders(&COMMANDERS_INSIGHT))
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = cast_test_commanders(&s, P0, 2);
    let drawn = |p| {
        let at = vec![Target::Player(p)];
        let s = cast_x(&s, P0, &COMMANDERS_INSIGHT, at, 3, Payment::from_pool());
        resolve_top(&s).player(p).hand.len()
    };
    assert_eq!((drawn(P0), drawn(P1)), (5, 3));
}
