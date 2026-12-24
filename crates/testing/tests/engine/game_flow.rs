//! The flow of a game: starting it, mulligans and opening-hand actions
//! (103), turn structure, priority passing (117), cleanup, ending the turn
//! early, winning and losing (104, 704), and `ApplyFlags::auto_pass`.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn game_starts_in_upkeep_with_opening_hands() {
    let g = Game::forests(20);
    assert_eq!(g.s.status, GameStatus::InProgress);
    assert_eq!(g.s.turn.number, 1);
    assert_eq!(g.s.turn.active_player, P0);
    assert_eq!(g.s.turn.step, Step::Upkeep);
    assert_eq!(g.s.priority, Some(P0));
    assert_eq!(g.s.expected_actor(), Some(P0));
    for p in [P0, P1] {
        assert_eq!(g.s.player(p).hand.len(), 7);
        assert_eq!(g.s.player(p).library.len(), 13);
        assert_eq!(g.life(p), 20);
    }
}

#[test]
fn starting_player_skips_first_draw_and_second_player_draws() {
    let mut g = Game::forests(20);
    g.advance_to(1, Step::PrecombatMain);
    assert_eq!(g.s.player(P0).hand.len(), 7, "rule 103.8a");
    g.advance_to(2, Step::PrecombatMain);
    assert_eq!(g.s.turn.active_player, P1);
    assert_eq!(g.s.player(P1).hand.len(), 8);
    g.advance_to(3, Step::PrecombatMain);
    assert_eq!(g.s.player(P0).hand.len(), 8);
}

#[test]
fn invalid_actions_leave_state_untouched() {
    let g = Game::forests(20);
    let before = g.s.clone();
    let forest = g.hand(P0, &FOREST);
    // Upkeep: not a main phase.
    assert_eq!(
        g.rejected(GameAction::play_land(P0, forest).build()),
        InvalidAction::SorceryTiming
    );
    // Not P1's priority.
    assert_eq!(
        g.rejected(GameAction::pass(P1)),
        InvalidAction::NoPriority { player: P1 }
    );
    // Nothing to decide.
    assert_eq!(
        g.rejected(GameAction::declare_attackers(P0, vec![]).build()),
        InvalidAction::NoDecisionPending
    );
    assert_eq!(g.s, before);
}

#[test]
fn play_land_tap_for_mana_and_cast_a_creature() {
    let mut g = Game::new(
        &[
            FOREST,
            LLANOWAR_ELVES,
            FOREST,
            FOREST,
            FOREST,
            FOREST,
            FOREST,
            FOREST,
        ],
        &[FOREST; 8],
    );
    g.advance_to(1, Step::PrecombatMain);
    g.play_land(P0, &FOREST);
    let forest = g.hand(P0, &FOREST);
    assert_eq!(
        g.rejected(GameAction::play_land(P0, forest).build()),
        InvalidAction::LandLimitReached
    );

    let elves = g.hand(P0, &LLANOWAR_ELVES);
    let err = g.rejected(GameAction::cast(P0, elves).build());
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");

    g.tap_for_mana(P0, &FOREST);
    assert_eq!(g.s.player(P0).mana_pool.get(ManaType::Green), 1);
    g.cast(P0, &LLANOWAR_ELVES, vec![]);
    assert!(g.s.player(P0).mana_pool.is_empty());
    assert_eq!(g.s.stack.len(), 1);
    // Caster keeps priority (rule 117.3c).
    assert_eq!(g.s.priority, Some(P0));

    g.resolve_top();
    let elves = g.bf(P0, &LLANOWAR_ELVES);
    assert!(g.s.stack.is_empty());
    assert_eq!(g.s.priority, Some(P0));
    assert_eq!(g.s.turn.step, Step::PrecombatMain);

    // Summoning sick: can't tap for mana this turn (rule 302.6)...
    let err = g.rejected(GameAction::activate(P0, elves, 0).build());
    assert_eq!(err, InvalidAction::SummoningSick { object: elves });
    // ...but can on the next turn, and the land untapped too.
    g.advance_to(3, Step::PrecombatMain);
    g.tap_for_mana(P0, &LLANOWAR_ELVES);
    g.tap_for_mana(P0, &FOREST);
    assert_eq!(g.s.player(P0).mana_pool.get(ManaType::Green), 2);
    // Mana empties between steps (rule 500.4).
    g.advance_to(3, Step::BeginningOfCombat);
    assert!(g.s.player(P0).mana_pool.is_empty());
}

/// Rules 100.4 / 400.11a: a player's sideboard starts the game outside it,
/// where a wish or learn can find it; the other player's is their own.
#[test]
fn sideboards_start_outside_the_game() {
    let mut config = GameConfig::two_player(
        cards::deck(&[FOREST; 20]).unwrap(),
        cards::deck(&[FOREST; 20]).unwrap(),
    )
    .with_sideboard(P0, cards::deck(&[OUST, LIGHTNING_BOLT]).unwrap());
    config.mulligans = false;
    let s = GameState::new(config).unwrap();
    let names: Vec<&str> = s
        .player(P0)
        .sideboard
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["Oust", "Lightning Bolt"]);
    assert!(s.player(P1).sideboard.is_empty());
    assert_eq!(s.player(P0).library.len() + s.player(P0).hand.len(), 20);
}

/// A `GameConfig` saved before sideboards loads with none.
#[test]
fn a_game_config_without_sideboards_loads() {
    let config = GameConfig::two_player(
        cards::deck(&[FOREST; 1]).unwrap(),
        cards::deck(&[FOREST; 1]).unwrap(),
    );
    let mut json = serde_json::to_value(&config).unwrap();
    for p in json["players"].as_array_mut().unwrap() {
        p.as_object_mut().unwrap().remove("sideboard");
    }
    let loaded: GameConfig = serde_json::from_value(json).unwrap();
    assert_eq!(loaded, config);
}

#[test]
fn london_mulligan() {
    let mut config = GameConfig::two_player(
        cards::deck(&[FOREST; 20]).unwrap(),
        cards::deck(&[FOREST; 20]).unwrap(),
    );
    config.starting_player = Some(P0);
    let mut g = Game {
        s: GameState::new(config).unwrap(),
    };
    assert_eq!(g.s.status, GameStatus::Mulligans);
    assert_eq!(g.s.pending, Some(Decision::Mulligan { player: P0 }));
    assert_eq!(
        g.rejected(GameAction::pass(P0)),
        InvalidAction::DecisionPending {
            decision: Box::new(Decision::Mulligan { player: P0 })
        }
    );

    g.act(GameAction::Mulligan { player: P0 });
    assert_eq!(g.s.pending, Some(Decision::Mulligan { player: P1 }));
    g.act(GameAction::KeepHand { player: P1 });
    // Round two: P0 redrew seven and decides again.
    assert_eq!(g.s.pending, Some(Decision::Mulligan { player: P0 }));
    assert_eq!(g.s.player(P0).hand.len(), 7);
    assert_eq!(g.s.player(P0).mulligans_taken, 1);
    g.act(GameAction::KeepHand { player: P0 });
    assert_eq!(
        g.s.pending,
        Some(Decision::PutOnBottom {
            player: P0,
            count: 1
        })
    );
    let bottom = g.s.player(P0).hand[0];
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: vec![bottom],
    });
    assert_eq!(g.s.player(P0).hand.len(), 6);
    assert_eq!(g.s.player(P0).library.len(), 14);
    assert_eq!(g.s.status, GameStatus::InProgress);
    assert_eq!(g.s.turn.step, Step::Upkeep);
}

#[test]
fn leyline_axe_begins_the_game_on_the_battlefield() {
    let mut deck0: Vec<OracleId> = vec![LEYLINE_AXE];
    deck0.extend(vec![FOREST; 20]);
    let deck1: Vec<OracleId> = vec![FOREST; 20];
    let g = Game::new(&deck0, &deck1);
    let axe = g.hand(P0, &LEYLINE_AXE);
    assert!(matches!(
        g.s.pending,
        Some(Decision::OpeningHand { player: P0, .. })
    ));
    let s = choose(&g.s, P0, vec![axe]);
    assert!(s.find_on_battlefield(P0, &LEYLINE_AXE).is_some());
    assert_eq!(s.turn.number, 1);
    assert!(s.priority.is_some() || s.pending.is_some());

    // Equipped creature: +1/+1, double strike, trample.
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_AXE, BEAR_CUB, FOREST, FOREST, FOREST])
        .build();
    let axe = s.find_on_battlefield(P0, &LEYLINE_AXE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            axe,
            0,
            vec![Target::Object(bear)],
            Payment::tap(&forests),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike) && s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn cleanup_discards_down_to_seven() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::End)
            .hand(P0, &[FOREST; 7])
            .hand(P0, &[BEAR_CUB; 3]),
    );
    assert_eq!(g.s.player(P0).hand.len(), 10);
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::Cleanup);
    assert_eq!(
        g.s.pending,
        Some(Decision::Discard {
            player: P0,
            count: 3
        })
    );
    let too_few = g.s.player(P0).hand[..2].to_vec();
    let err = g.rejected(GameAction::ChooseObjects {
        player: P0,
        objects: too_few,
    });
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }));
    let bears: Vec<ObjectId> =
        g.s.player(P0)
            .hand
            .iter()
            .copied()
            .filter(|id| g.s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&BEAR_CUB))
            .collect();
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: bears,
    });
    assert_eq!(g.s.player(P0).hand.len(), 7);
    assert_eq!(g.s.player(P0).graveyard.len(), 3);
    assert_eq!(g.s.turn.number, 2);
    assert_eq!(g.s.turn.step, Step::Upkeep);
}

#[test]
fn time_stop_ends_the_turn() {
    // Rule 725.1: the spell itself is exiled and the turn skips to cleanup.
    let s = Scenario::new()
        .battlefield(P1, &[ISLAND; 6])
        .hand(P1, &[TIME_STOP])
        .hand(
            P0,
            &[
                BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB,
            ],
        )
        .library(P1, &[FOREST; 3])
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = resolve_top(&cast(&s, P1, &TIME_STOP, vec![], Payment::tap(&islands)));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(TIME_STOP))
    );
    // Cleanup: P0 discards down to seven, then it's P1's turn.
    assert!(matches!(
        s.pending,
        Some(Decision::Discard {
            player: P0,
            count: 1
        })
    ));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    let s = advance_until(&s, |s| s.priority.is_some());
    assert_eq!(s.turn.active_player, P1);
    assert_eq!(s.turn.number, 2);
}

#[test]
fn drawing_from_an_empty_library_loses() {
    let mut g = Game::new(&[FOREST; 7], &[FOREST; 8]);
    g.advance_to(1, Step::End);
    assert!(!g.s.is_finished());
    // P1's draw on turn 2 is fine, P0's draw on turn 3 is not.
    g.advance_to(3, Step::Upkeep);
    g.pass();
    g.pass();
    assert_eq!(g.s.status, GameStatus::Finished { winner: Some(P1) });
    assert_eq!(g.s.player(P0).status, PlayerStatus::Lost);
    assert_eq!(g.rejected(GameAction::pass(P1)), InvalidAction::GameOver);
}

#[test]
fn lethal_damage_ends_the_game() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .life(P1, 3)
            .battlefield(P0, &[BEAR_CUB, GIGANTOSAURUS]),
    );
    let bear = g.bf(P0, &BEAR_CUB);
    let giant = g.bf(P0, &GIGANTOSAURUS);
    g.attack(P0, &[bear, giant], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[]);
    g.step_forward();
    g.step_forward();
    assert!(g.s.is_finished());
    assert_eq!(g.s.status, GameStatus::Finished { winner: Some(P0) });
    assert!(g.life(P1) <= 0);
}

#[test]
fn cant_lose_the_game() {
    // Herald of Eternal Dawn at 0 life (rule 704.5a overridden).
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_ETERNAL_DAWN])
        .life(P0, 0)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.player(P0).in_game());
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .life(P0, 0)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(!s.player(P0).in_game());
}

#[test]
fn boltwave_hits_each_opponent_and_concede_ends_the_game() {
    let mut g = Game::from(
        Scenario::new()
            .hand(P0, &[BOLTWAVE])
            .mana(P0, ManaType::Red, 1),
    );
    let bolt = g.hand(P0, &BOLTWAVE);
    g.act(GameAction::cast(P0, bolt).build());
    g.resolve_top();
    assert_eq!(g.life(P1), 17);
    assert_eq!(g.life(P0), 20);
    g.act(GameAction::Concede { player: P1 });
    assert_eq!(g.s.status, GameStatus::Finished { winner: Some(P0) });
}

// ----- ApplyFlags::auto_pass ---------------------------------------------

#[test]
fn auto_pass_moves_an_empty_stack_to_the_next_step() {
    let s = Scenario::new().build();
    let without = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(without.priority, Some(P1));
    assert_eq!(without.turn.step, Step::PrecombatMain);

    let next = apply(&s, GameAction::pass(P0), &ApplyFlags::auto_pass(&[P1])).unwrap();
    assert_eq!(next.turn.step, Step::BeginningOfCombat, "rule 117.4");
    assert_eq!(next.priority, Some(P0), "rule 117.3a");
}

#[test]
fn auto_pass_resolves_the_top_of_the_stack_and_returns_priority() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = s.find_in_hand(P0, &BURST_LIGHTNING).unwrap();
    let flags = ApplyFlags::auto_pass(&[P1]);
    let cast = apply(
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::tap(&[mountain]))
            .build(),
        &flags,
    )
    .unwrap();
    assert_eq!(cast.stack.len(), 1, "the caster keeps priority (117.3c)");
    assert_eq!(cast.priority, Some(P0));

    let next = apply(&cast, GameAction::pass(P0), &flags).unwrap();
    assert!(next.stack.is_empty());
    assert_eq!(next.player(P1).life, 18);
    assert_eq!(next.turn.step, Step::PrecombatMain);
    assert_eq!(next.priority, Some(P0), "rule 117.3b");
}

#[test]
fn auto_pass_stops_at_a_decision_even_for_an_auto_passing_player() {
    let s = Scenario::new().battlefield(P0, &[SAVANNAH_LIONS]).build();
    let next = apply(&s, GameAction::pass(P0), &ApplyFlags::auto_pass(&[P0, P1])).unwrap();
    assert_eq!(next.turn.step, Step::DeclareAttackers);
    assert!(matches!(
        next.pending,
        Some(Decision::DeclareAttackers { player }) if player == P0
    ));
}

/// Rule 103.6b: Chancellor of the Dross is revealed from the opening hand
/// (it stays there); at the beginning of the first upkeep its effect
/// happens.
#[test]
fn chancellor_of_the_dross_is_revealed_from_the_opening_hand() {
    let mut deck0: Vec<OracleId> = vec![CHANCELLOR_OF_THE_DROSS];
    deck0.extend(vec![SWAMP; 20]);
    let deck1: Vec<OracleId> = vec![FOREST; 20];
    let g = Game::new(&deck0, &deck1);
    let chancellor = g.hand(P0, &CHANCELLOR_OF_THE_DROSS);
    assert!(matches!(
        g.s.pending,
        Some(Decision::OpeningHand { player: P0, .. })
    ));
    let s = choose(&g.s, P0, vec![chancellor]);
    assert!(s.find_in_hand(P0, &CHANCELLOR_OF_THE_DROSS).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 103.5b: "any time you could mulligan and this card is in your hand,
/// you may exile all the cards from your hand, then draw that many cards":
/// not a mulligan, and the player then decides again.
#[test]
fn a_card_may_replace_the_opening_hand() {
    let powder = CardDefinition::artifact(OracleId::new("test-powder"), "Powder", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::MayExileHandWhenDecidingToMulligan,
        ));
    let mut deck = vec![powder; 7];
    deck.extend(cards::deck(&[FOREST; 13]).unwrap());
    let mut config = GameConfig::two_player(deck, cards::deck(&[FOREST; 20]).unwrap());
    config.starting_player = Some(P0);
    let mut g = Game {
        s: GameState::new(config).unwrap(),
    };
    // A mulligan until there's one in hand.
    while g.s.find_in_hand_named(P0, "Powder").is_none() {
        g.act(GameAction::Mulligan { player: P0 });
        if g.s.pending == Some(Decision::Mulligan { player: P1 }) {
            g.act(GameAction::KeepHand { player: P1 });
        }
    }
    let taken = g.s.player(P0).mulligans_taken;
    let hand = g.s.player(P0).hand.clone();
    let powder = g.s.find_in_hand_named(P0, "Powder").unwrap();
    let forest = g.s.find_in_hand(P0, &FOREST);
    let using = |card| GameAction::ChooseObjects {
        player: P0,
        objects: vec![card],
    };
    if let Some(forest) = forest {
        g.rejected(using(forest));
    }
    let Some(queries::request::Request { asked, .. }) = queries::request(&g.s) else {
        panic!("a request");
    };
    assert!(asked.allows(&using(powder)));
    let library = g.s.player(P0).library.len();
    g.act(using(powder));
    assert_eq!(g.s.pending, Some(Decision::Mulligan { player: P0 }));
    let p = g.s.player(P0);
    assert_eq!(p.mulligans_taken, taken);
    assert_eq!((p.hand.len(), p.library.len()), (7, library - 7));
    let exiled = exiled_owned_by(&g.s, P0);
    assert_eq!(exiled.len(), hand.len());
    // They stay exiled through a later mulligan.
    g.act(GameAction::Mulligan { player: P0 });
    assert_eq!(exiled_owned_by(&g.s, P0), exiled);
}

/// Rules 103.2a / 100.4: the starting deck's size is the deck's as the
/// game began, not the sideboard's cards or what's left of the library; a
/// position says it.
#[test]
fn the_starting_deck_size_is_the_deck_the_game_began_with() {
    let config = GameConfig::two_player(
        cards::deck(&[FOREST; 43]).unwrap(),
        cards::deck(&[FOREST; 60]).unwrap(),
    )
    .with_sideboard(P0, cards::deck(&[FOREST; 15]).unwrap());
    let s = GameState::new(config).unwrap();
    let size = |s: &GameState, p| {
        s.evaluate_amount(&Amount::StartingDeckSize(PlayerRef::Controller), p, None)
    };
    assert_eq!((size(&s, P0), size(&s, P1)), (43, 60));
    let s = Scenario::new().starting_deck(P1, 200).build();
    assert_eq!((size(&s, P0), size(&s, P1)), (0, 200));
}
