//! Scourge (SCG): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Day of the Dragons: a Dragon for each creature, until it leaves.
#[test]
fn day_of_the_dragons_swaps_creatures_for_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, STORM_CROW])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DAY_OF_THE_DRAGONS, DISENCHANT])
        .mana(P0, ManaType::Blue, 7)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_THE_DRAGONS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let dragons = s.creatures_controlled_by(P0);
    assert_eq!(dragons.len(), 2);
    assert_eq!(pt(&s, dragons[0]), (5, 5));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    let day = Target::Object(bf(&s, P0, &DAY_OF_THE_DRAGONS));
    let s = resolve_top(&play(&s, P0, &DISENCHANT, vec![day]));
    assert_eq!(s.creatures_controlled_by(P0).len(), 2);
    assert!(s.find_on_battlefield(P0, &STORM_CROW).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Decree of Silence counters three spells, then goes; cycled, it counters
/// one.
#[test]
fn decree_of_silence_counters_three_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DECREE_OF_SILENCE])
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 3)
        .build();
    let mut s = s;
    for left in [true, true, false] {
        s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        s = resolve_top(&s);
        assert!(s.stack.is_empty());
        let still = s.find_on_battlefield(P0, &DECREE_OF_SILENCE).is_some();
        assert_eq!(still, left);
    }
    assert_eq!(s.player(P0).life, 20);
}

/// Decree of Silence, cycled, may counter a spell.
#[test]
fn decree_of_silence_cycled_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DECREE_OF_SILENCE])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 2)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = cycle(&act(&s, GameAction::pass(P1)), P0, &DECREE_OF_SILENCE);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(shock)])
    } else {
        s
    };
    let s = resolve_stack(&option(&resolve_top(&s), P0, 1));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Long-Term Plans: the card ends up third from the top.
#[test]
fn long_term_plans_hides_a_card_third() {
    let s = Scenario::new()
        .hand(P0, &[LONG_TERM_PLANS])
        .library(P0, &[SHIVAN_DRAGON, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = play(&s, P0, &LONG_TERM_PLANS, vec![]);
    let dragon = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    let library: Vec<_> = s.player(P0).library.iter().collect();
    let place = library
        .iter()
        .position(|id| s.object(**id).unwrap().card.oracle_id == Some(SHIVAN_DRAGON));
    assert_eq!(library.len(), 5);
    // The third from the top, whichever end the top is.
    assert_eq!(place, Some(2));
}

/// Parallel Thoughts: draws may be taken from the exiled pile instead.
#[test]
fn parallel_thoughts_stocks_a_pile() {
    let mut deck = vec![SHOCK; 7];
    deck.extend(vec![GRIZZLY_BEARS; 4]);
    let s = Scenario::new()
        .hand(P0, &[PARALLEL_THOUGHTS, CONCENTRATE])
        .library(P0, &deck)
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_top(&play(&s, P0, &PARALLEL_THOUGHTS, vec![]));
    let shocks: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(SHOCK))
        .collect();
    let s = choose(&s, P0, shocks);
    assert_eq!(exiled_owned_by(&s, P0).len(), 7);
    let s = play(&s, P0, &CONCENTRATE, vec![]);
    let s = option(&option(&option(&s, P0, 1), P0, 1), P0, 0);
    assert_eq!(exiled_owned_by(&s, P0).len(), 5);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Mistform Warchief: cheaper for creature spells sharing its type, which it
/// can change.
#[test]
fn mistform_warchief_discounts_its_type() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTFORM_WARCHIEF])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = |s: &GameState| try_cast(s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(bears(&s).is_err());
    let s = resolve_top(&use_ability(&s, P0, &MISTFORM_WARCHIEF, "becomes", vec![]).unwrap());
    let s = name(&s, P0, "Bear");
    assert!(bears(&s).is_ok());
}

/// Mind's Desire: the exiled card is free this turn, and storm copies it.
#[test]
fn minds_desire_plays_for_free() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, MINDS_DESIRE])
        .library(P0, &[SHIVAN_DRAGON, SHIVAN_DRAGON, SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = resolve_stack(&cast(&s, P0, &MINDS_DESIRE, vec![], Payment::from_pool()));
    let exiled = exiled_owned_by(&s, P0);
    assert_eq!(exiled.len(), 2);
    let free = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let s = cast_from(&s, P0, exiled[0], vec![], free).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Mischievous Quanar copies a spell as it's turned face up, and hides again.
#[test]
fn mischievous_quanar_copies_and_hides() {
    let s = Scenario::new()
        .hand(P0, &[MISCHIEVOUS_QUANAR, SHOCK])
        .mana(P0, ManaType::Blue, 11)
        .mana(P0, ManaType::Red, 1)
        .build();
    let (s, quanar) = play_face_down(&s, P0, &MISCHIEVOUS_QUANAR);
    // {R} may have gone to the morph.
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = turn_face_up(&s, P0, quanar, 0);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(shock)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 16);
    let s = Scenario::new().mana(P0, ManaType::Blue, 5).add_to(&s);
    let hide = use_ability(&s, P0, &MISCHIEVOUS_QUANAR, "face down", vec![]);
    let s = resolve_top(&hide.unwrap());
    assert_eq!(pt(&s, quanar), (2, 2));
}

/// Faces of the Past: tap the untapped or untap the tapped, of the dead
/// creature's types.
#[test]
fn faces_of_the_past_taps_or_untaps_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FACES_OF_THE_PAST, GOBLIN_PIKER])
        .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT, ELVISH_WARRIOR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let victim = Target::Object(bf(&s, P1, &GOBLIN_PIKER));
    let s = option(&resolve_top(&play(&s, P0, &SHOCK, vec![victim])), P0, 0);
    let tapped = |p, card: &OracleId| s.object(bf(&s, p, card)).unwrap().tapped;
    assert!(tapped(P0, &GOBLIN_PIKER));
    // A Warrior too, but no Giant.
    assert!(tapped(P1, &ELVISH_WARRIOR));
    assert!(!tapped(P1, &HILL_GIANT));
}

/// Faces of the Past: the creature types are those the creature had as it
/// died (rule 603.10a), not its card's.
#[test]
fn faces_of_the_past_looks_at_the_creature_as_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[FACES_OF_THE_PAST, AMOEBOID_CHANGELING])
        .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let victim = Target::Object(bf(&s, P1, &GOBLIN_PIKER));
    let changeling = bf(&s, P0, &AMOEBOID_CHANGELING);
    let s = activate(&s, P0, changeling, 1, vec![victim], Payment::default()).unwrap();
    let s = play(&resolve_top(&s), P0, &SHOCK, vec![victim]);
    let s = option(&resolve_top(&s), P0, 0);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.object(giant).unwrap().tapped, "it was a Giant too");
}

/// Metamorphose: the opponent may put a permanent card in for it.
#[test]
fn metamorphose_trades_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK, SHIVAN_DRAGON])
        .hand(P0, &[METAMORPHOSE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &METAMORPHOSE, vec![giant]);
    let dragon = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P1, vec![dragon]);
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
    assert!(find_in_library(&s, P1, &HILL_GIANT).is_some());
}

/// Pemmin's Aura: +1/-1 or -1/+1, chosen as it resolves.
#[test]
fn pemmins_aura_shifts_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &PEMMINS_AURA, P0, &HILL_GIANT)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&use_ability(&s, P0, &PEMMINS_AURA, "+1/-1", vec![]).unwrap());
    assert_eq!(pt(&option(&s, P0, 0), giant), (4, 2));
    assert_eq!(pt(&option(&s, P0, 1), giant), (2, 4));
}

/// Parallel Thoughts: a library of fewer than seven cards is exiled whole,
/// and an empty pile still lets draws be skipped (rulings).
#[test]
fn parallel_thoughts_with_an_empty_pile_skips_draws() {
    let s = Scenario::new()
        .hand(P0, &[PARALLEL_THOUGHTS, CONCENTRATE])
        .library(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let mut s = resolve_top(&play(&s, P0, &PARALLEL_THOUGHTS, vec![]));
    if s.pending.is_some() {
        let library = s.player(P0).library.to_vec();
        s = choose(&s, P0, library);
    }
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let mut s = play(&s, P0, &CONCENTRATE, vec![]);
    for _ in 0..3 {
        s = option(&s, P0, 1);
    }
    // Two cards from the pile; the third draw, from an empty library, is
    // skipped.
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = act(&s, GameAction::pass(P0));
    assert!(!matches!(s.status, GameStatus::Finished { .. }));
}
