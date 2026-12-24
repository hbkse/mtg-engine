//! Rules-conformance suite for starting and ending the game, turn-based
//! actions and state-based actions (rules 103, 104, 703, 704), written from
//! the Comprehensive Rules text with test cards built here: who starts,
//! the opening hand and mulligans, opening-hand actions, the ways to win,
//! lose and draw, the turn-based actions in their order, and the
//! state-based actions — all performed at once, before triggers, never
//! during a resolution, and looking back to the state before them.
//! Behaviour already tested elsewhere (`game_flow`, `state_based_actions`,
//! `rules_game_end`, `rules_conformance_turn`, the legend, world, loyalty,
//! Saga and battle files) isn't repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-game-{name}"))
}

/// A vanilla creature costing {0}.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", &["Beast"], power, toughness)
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}").spell(targets, effect)
}

/// A free artifact with "`trigger`, `effect`".
fn trigger_artifact(name: &str, trigger: Trigger, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(id(name), name, "{0}")
        .with_ability(Ability::triggered(trigger, vec![], effect).with_text("Do it."))
}

/// Casts the card named `name` from `player`'s hand for free.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    cast_from(s, player, card, targets, Payment::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn lose_life(player: PlayerRef, amount: i32) -> Effect {
    Effect::LoseLife {
        player,
        amount: Amount::Fixed(amount),
    }
}

fn gain_life(player: PlayerRef, amount: i32) -> Effect {
    Effect::GainLife {
        player,
        amount: Amount::Fixed(amount),
    }
}

fn draw(player: PlayerRef, count: i32) -> Effect {
    Effect::DrawCards {
        player,
        count: Amount::Fixed(count),
    }
}

/// `n` distinct vanilla cards, "Card 0" .. "Card n-1".
fn distinct_deck(n: usize) -> Vec<CardDefinition> {
    (0..n)
        .map(|i| creature(&format!("Card {i}"), 1, 1))
        .collect()
}

/// A two-player game of `deck0` and `deck1`, unshuffled, with `starting`
/// taking the first turn and mulligans asked when `mulligans`.
fn new_game(
    deck0: Vec<CardDefinition>,
    deck1: Vec<CardDefinition>,
    starting: Option<PlayerId>,
    mulligans: bool,
) -> GameState {
    let mut config = GameConfig::two_player(deck0, deck1);
    config.shuffle = false;
    config.starting_player = starting;
    config.mulligans = mulligans;
    GameState::new(config).unwrap()
}

fn hand_names(s: &GameState, player: PlayerId) -> Vec<String> {
    s.player(player)
        .hand
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

// ----- 103: starting the game ------------------------------------------------

/// Rules 103.1 / 103.8: the starting player takes the first turn: the one
/// chosen, or, with nobody chosen, one picked at random (either player can
/// be picked).
#[test]
fn rule_103_1_the_starting_player_takes_the_first_turn() {
    let s = new_game(distinct_deck(20), distinct_deck(20), Some(P1), false);
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.turn.number, 1);
    assert_eq!(s.turn.active_player, P1);
    let mut starters = vec![];
    for seed in 0..32 {
        let mut config = GameConfig::two_player(distinct_deck(20), distinct_deck(20));
        config.mulligans = false;
        config.seed = seed;
        starters.push(GameState::new(config).unwrap().turn.active_player);
    }
    assert!(
        starters.contains(&P0) && starters.contains(&P1),
        "{starters:?}"
    );
}

/// Rule 103.3: each player shuffles their deck, which becomes their
/// library: the same cards, in a random order.
#[test]
fn rule_103_3_each_deck_is_shuffled_into_the_library() {
    let deck = distinct_deck(40);
    let mut config = GameConfig::two_player(deck.clone(), deck.clone());
    config.mulligans = false;
    config.starting_player = Some(P0);
    let s = GameState::new(config).unwrap();
    for p in [P0, P1] {
        let mut order: Vec<String> = hand_names(&s, p);
        order.extend(
            s.player(p)
                .library
                .iter()
                .map(|id| s.object(*id).unwrap().card.name.clone()),
        );
        let printed: Vec<String> = deck.iter().map(|c| c.name.clone()).collect();
        assert_ne!(order, printed, "{p:?}'s deck was shuffled");
        let mut sorted = order.clone();
        sorted.sort();
        let mut printed_sorted = printed.clone();
        printed_sorted.sort();
        assert_eq!(sorted, printed_sorted, "the same cards");
    }
}

/// Rules 103.4 / 103.5 / 119.1 / 101.4e: each player begins with 20 life
/// and draws seven cards; the starting player, considered the active
/// player while the game starts, declares a mulligan first.
#[test]
fn rule_103_4_starting_life_and_opening_hands() {
    let s = new_game(distinct_deck(20), distinct_deck(20), Some(P1), true);
    assert_eq!(s.status, GameStatus::Mulligans);
    for p in [P0, P1] {
        assert_eq!(s.player(p).life, 20, "rule 103.4");
        assert_eq!(s.player(p).hand.len(), 7, "rule 103.5");
        assert_eq!(s.player(p).library.len(), 13);
    }
    assert_eq!(
        s.pending,
        Some(Decision::Mulligan { player: P1 }),
        "the starting player declares first"
    );
}

/// Rule 103.5: once every player has declared, those who mulligan do so
/// at the same time; a player who kept takes no further mulligans; the
/// one who mulliganed puts as many cards on the bottom as mulligans taken.
#[test]
fn rule_103_5_mulligans_are_taken_together_and_keeping_is_final() {
    let s = new_game(distinct_deck(20), distinct_deck(20), Some(P0), true);
    let s = act(&s, GameAction::Mulligan { player: P0 });
    assert_eq!(
        s.player(P0).mulligans_taken,
        0,
        "nobody mulligans before every player has declared"
    );
    let s = act(&s, GameAction::Mulligan { player: P1 });
    assert_eq!(s.player(P0).mulligans_taken, 1);
    assert_eq!(s.player(P1).mulligans_taken, 1);
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 7, "a new hand of seven");
        assert_eq!(s.player(p).library.len(), 13);
    }
    // P0 keeps and bottoms one; P1 mulligans again, alone.
    let s = act(&s, GameAction::KeepHand { player: P0 });
    assert_eq!(
        s.pending,
        Some(Decision::PutOnBottom {
            player: P0,
            count: 1
        })
    );
    let bottom = s.player(P0).hand[0];
    let bottom_name = s.object(bottom).unwrap().card.name.clone();
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bottom],
        },
    );
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(last).unwrap().card.name,
        bottom_name,
        "on the bottom"
    );
    assert_eq!(s.player(P0).hand.len(), 6);
    assert_eq!(s.pending, Some(Decision::Mulligan { player: P1 }));
    let s = act(&s, GameAction::Mulligan { player: P1 });
    assert_eq!(s.player(P0).mulligans_taken, 1, "P0 kept: no more");
    assert_eq!(s.player(P1).mulligans_taken, 2);
    assert_eq!(s.pending, Some(Decision::Mulligan { player: P1 }));
}

/// Rule 103.5: "A player can take mulligans until their opening hand would
/// be zero cards, after which they may not take further mulligans."
#[test]
fn rule_103_5_no_mulligan_past_an_opening_hand_of_zero() {
    let mut s = new_game(distinct_deck(20), distinct_deck(20), Some(P0), true);
    s = act(&s, GameAction::KeepHand { player: P0 });
    // P1 mulligans seven times: their opening hand would be zero cards.
    for _ in 0..7 {
        assert_eq!(s.pending, Some(Decision::Mulligan { player: P1 }));
        s = act(&s, GameAction::Mulligan { player: P1 });
    }
    assert_eq!(s.player(P1).mulligans_taken, 7);
    let err = apply(&s, GameAction::Mulligan { player: P1 }, &ApplyFlags::NONE);
    assert!(
        matches!(err, Err(InvalidAction::InvalidChoice { .. })),
        "an eighth mulligan: {err:?}"
    );
    let s = act(&s, GameAction::KeepHand { player: P1 });
    let hand = s.player(P1).hand.clone();
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: hand,
        },
    );
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.status, GameStatus::InProgress);
}

/// A card with "If this card is in your opening hand, you may begin the
/// game with it on the battlefield."
fn leyline(name: &str) -> CardDefinition {
    CardDefinition::enchantment(id(name), name, "{4}").with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield(),
    ))
}

/// Rules 103.6 / 103.6a / 101.4e: after mulligans, the starting player takes their
/// opening-hand actions first, then the other player; a card chosen
/// begins the game on the battlefield, one not chosen stays in hand.
#[test]
fn rule_103_6a_opening_hand_actions_starting_player_first() {
    let mut deck0 = vec![leyline("Leyline A"), leyline("Leyline B")];
    deck0.extend(distinct_deck(18));
    let mut deck1 = vec![leyline("Leyline C")];
    deck1.extend(distinct_deck(19));
    let s = new_game(deck0, deck1, Some(P1), true);
    let s = act(&s, GameAction::KeepHand { player: P1 });
    let s = act(&s, GameAction::KeepHand { player: P0 });
    let Some(Decision::OpeningHand {
        player, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(player, P1, "the starting player first");
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: candidates,
        },
    );
    let Some(Decision::OpeningHand {
        player, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(player, P0);
    assert_eq!(candidates.len(), 2);
    let a = s.find_in_hand_named(P0, "Leyline A").unwrap();
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![a],
        },
    );
    assert_eq!(s.status, GameStatus::InProgress);
    assert!(s.find_on_battlefield_named(P1, "Leyline C").is_some());
    assert!(s.find_on_battlefield_named(P0, "Leyline A").is_some());
    assert!(s.find_in_hand_named(P0, "Leyline B").is_some());
    assert_eq!(s.player(P0).hand.len(), 6);
}

/// Rule 103.6b: a card revealed from the opening hand stays in the hand;
/// what revealing it does happens at the beginning of the first upkeep.
#[test]
fn rule_103_6b_a_card_revealed_from_the_opening_hand_stays_there() {
    let chancellor =
        CardDefinition::creature(id("Chancellor"), "Chancellor", "{7}", &["Horror"], 6, 6)
            .with_ability(Ability::Static(
                StaticAbility::may_reveal_from_opening_hand(gain_life(PlayerRef::Controller, 3)),
            ));
    let mut deck0 = vec![chancellor];
    deck0.extend(distinct_deck(19));
    let s = new_game(deck0, distinct_deck(20), Some(P1), true);
    let s = act(&s, GameAction::KeepHand { player: P1 });
    let s = act(&s, GameAction::KeepHand { player: P0 });
    let c = s.find_in_hand_named(P0, "Chancellor").unwrap();
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![c],
        },
    );
    assert!(s.find_in_hand_named(P0, "Chancellor").is_some());
    assert_eq!(s.turn.step, Step::Upkeep);
    assert_eq!(
        s.stack.len(),
        1,
        "the revealed card's effect, at the first upkeep"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// A land with Gemstone Caverns' opening-hand action: "If this card is in
/// your opening hand and you're not the starting player, you may begin the
/// game with it on the battlefield with a luck counter on it. If you do,
/// exile a card from your hand."
fn caverns() -> CardDefinition {
    CardDefinition::land(id("Caverns"), "Caverns").with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield()
            .if_not_starting_player()
            .beginning_with_counters(CounterKind::Named("luck".into()), 1)
            .then_exile_from_hand(1),
    ))
}

/// Rule 103.6a: an opening-hand action may be only for the player who
/// isn't the starting player, put counters on the card as it begins the
/// game on the battlefield, and ask for a card from the hand to be exiled
/// ("if you do, exile a card from your hand").
#[test]
fn rule_103_6a_begin_on_the_battlefield_with_terms() {
    let mut deck0 = vec![caverns()];
    deck0.extend(distinct_deck(19));
    let mut deck1 = vec![caverns()];
    deck1.extend(distinct_deck(19));
    let s = new_game(deck0, deck1, Some(P1), true);
    let s = act(&s, GameAction::KeepHand { player: P1 });
    let s = act(&s, GameAction::KeepHand { player: P0 });
    // P1 is the starting player: only P0 is asked.
    let Some(Decision::OpeningHand {
        player, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(player, P0);
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: candidates,
        },
    );
    let caverns = s.find_on_battlefield_named(P0, "Caverns").unwrap();
    assert_eq!(
        s.object(caverns)
            .unwrap()
            .counter(&CounterKind::Named("luck".into())),
        1
    );
    let Some(Decision::OpeningHand {
        player,
        candidates,
        exiling_for,
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(player, P0);
    assert_eq!(exiling_for, vec![(caverns, 1)]);
    assert_eq!(candidates.len(), 6);
    assert_prompt_readable("exile for Caverns", &s);
    // Exactly one card.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![candidates[0]],
        },
    );
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.player(P0).hand.len(), 5);
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_in_hand_named(P1, "Caverns").is_some());
}

/// Rules 103.6b / 603.7: revealing a card from the opening hand may create a
/// delayed triggered ability that triggers on something other than the first
/// upkeep: "when each opponent casts their first spell of the game" is the
/// next time an opponent casts a spell, and is about that spell.
#[test]
fn rule_103_6b_reveal_with_a_delayed_trigger_at_another_time() {
    let annex = CardDefinition::creature(id("Annex"), "Annex", "{7}", &["Horror"], 5, 6)
        .with_ability(Ability::Static(
            StaticAbility::may_reveal_from_opening_hand_at(
                mtg_engine::state::DelayedAt::NextTime(Box::new(Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell(),
                ))),
                Effect::counter(Objects::Triggering),
            ),
        ));
    let mut deck0 = vec![annex];
    deck0.extend(distinct_deck(19));
    let s = new_game(deck0, distinct_deck(20), Some(P1), true);
    let s = act(&s, GameAction::KeepHand { player: P1 });
    let s = act(&s, GameAction::KeepHand { player: P0 });
    let annex = s.find_in_hand_named(P0, "Annex").unwrap();
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![annex],
        },
    );
    assert!(log_names(&s, P1, "Annex"), "701.20a: shown to everyone");
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(s.stack.is_empty(), "nothing at the first upkeep");
    let card = s.find_in_hand_named(P1, "Card 0").unwrap();
    let s = act(&s, GameAction::cast(P1, card).build());
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "countered");
    assert!(s.find_on_battlefield_named(P1, "Card 0").is_none());
    let card = s.find_in_hand_named(P1, "Card 1").unwrap();
    let s = act(&s, GameAction::cast(P1, card).build());
    assert_eq!(s.stack.len(), 1, "only the first spell");
}

/// Rules 103.8 / 103.8a: in a two-player game the starting player skips
/// the draw step of their first turn; the other player draws on theirs.
#[test]
fn rule_103_8a_the_starting_player_skips_their_first_draw() {
    let s = new_game(distinct_deck(20), distinct_deck(20), Some(P1), false);
    assert_eq!(s.turn.active_player, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P1).hand.len(), 7, "no draw on the first turn");
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.player(P0).hand.len(), 8);
}

// ----- 104: ending the game --------------------------------------------------

/// Rules 104.1 / 104.2a / 104.3e: the game ends the moment a player loses
/// and the other is the last one in it: the rest of the effect ("then you
/// lose the game") never happens, so it's a win, not a draw.
#[test]
fn rule_104_1_the_game_ends_immediately() {
    let card = instant(
        "Mutual Ruin",
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::LoseGame {
                player: PlayerRef::Target(0),
            },
            Effect::LoseGame {
                player: PlayerRef::Controller,
            },
        ]),
    );
    let s = Scenario::new().card_in_hand(P0, card).build();
    let s = resolve_top(&cast_named(&s, P0, "Mutual Ruin", vec![Target::Player(P1)]));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    assert_eq!(s.player(P0).status, PlayerStatus::Won);
    assert_eq!(
        apply(&s, GameAction::pass(P0), &ApplyFlags::NONE),
        Err(InvalidAction::GameOver)
    );
}

/// Rules 104.2 / 104.2a / 104.3 / 104.3a: a player may concede at any
/// time, even while the other player has a decision to make, and loses;
/// the player left wins, though an effect says their opponents can't win
/// (104.2a overrides it), and conceding works though the conceding player
/// "can't lose the game".
#[test]
fn rule_104_3a_conceding_loses_and_the_last_player_wins() {
    let cant_lose = CardDefinition::enchantment(id("Eternal"), "Eternal", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, cant_lose)
        .build();
    assert_eq!(s.pending, Some(Decision::DeclareAttackers { player: P0 }));
    let s = act(&s, GameAction::Concede { player: P1 });
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Rules 104.3b / 119.6 / 704.4 / 704.5a: a player at 0 or less life loses the
/// next time a player would receive priority — not while the spell is
/// still resolving: "loses 20 life, then gains 1" leaves them in the game.
#[test]
fn rule_104_3b_zero_life_loses_only_when_checked() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Near Miss",
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    lose_life(PlayerRef::Target(0), 20),
                    gain_life(PlayerRef::Target(0), 1),
                ]),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Drain",
                vec![TargetSpec::player()],
                lose_life(PlayerRef::Target(0), 1),
            ),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Near Miss", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 1);
    assert!(s.player(P1).in_game());
    let s = resolve_top(&cast_named(&s, P0, "Drain", vec![Target::Player(P1)]));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Rules 104.3c / 704.5b / 121.4: a player required to draw more cards
/// than are left draws the rest, then loses when state-based actions are
/// checked; a player with an empty library who doesn't draw doesn't lose.
#[test]
fn rule_104_3c_drawing_more_than_the_library_draws_the_rest_then_loses() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Flood",
                vec![TargetSpec::player()],
                draw(PlayerRef::Target(0), 3),
            ),
        )
        .build();
    // An empty library alone: P0 passes, P1 has priority, still in.
    let passed = act(&s, GameAction::pass(P0));
    assert!(passed.player(P1).in_game());
    let s = Scenario::new().unknown_library(P1, 2).add_to(&s);
    let s = resolve_top(&cast_named(&s, P0, "Flood", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).hand.len(), 2, "drew the remaining cards");
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Rules 104.3d / 704.5c: ten or more poison counters lose the game;
/// nine don't.
#[test]
fn rule_104_3d_ten_poison_counters_lose() {
    let poison = |name: &str, n: i32| {
        instant(
            name,
            vec![TargetSpec::player()],
            Effect::poison_counters(PlayerRef::Target(0), n),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, poison("Nine", 9))
        .card_in_hand(P0, poison("One", 1))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Nine", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).poison(), 9);
    assert!(s.player(P1).in_game());
    let s = resolve_top(&cast_named(&s, P0, "One", vec![Target::Player(P1)]));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Rules 104.4 / 104.4a / 704.3: players who lose by different
/// state-based actions in the same check lose simultaneously: the game is
/// a draw.
#[test]
fn rule_104_4a_players_losing_together_draw_the_game() {
    let card = instant(
        "Double Doom",
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            lose_life(PlayerRef::Controller, 20),
            Effect::poison_counters(PlayerRef::Target(0), 10),
        ]),
    );
    let s = Scenario::new().card_in_hand(P0, card).build();
    let s = resolve_top(&cast_named(&s, P0, "Double Doom", vec![Target::Player(P1)]));
    assert_eq!(s.status, GameStatus::Finished { winner: None });
    assert_eq!(s.player(P0).status, PlayerStatus::Lost);
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
}

/// Rules 704.5a-c / 704.7: one player meeting all three game-loss
/// conditions at once loses once; the other wins.
#[test]
fn rule_704_7_one_player_meeting_every_loss_condition_loses_once() {
    let card = instant(
        "Total Ruin",
        vec![],
        Effect::seq(vec![
            lose_life(PlayerRef::Controller, 20),
            Effect::poison_counters(PlayerRef::Controller, 10),
            draw(PlayerRef::Controller, 1),
        ]),
    );
    let s = Scenario::new().card_in_hand(P0, card).build();
    let s = resolve_top(&cast_named(&s, P0, "Total Ruin", vec![]));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
    let losses = queries::log_text(&s)
        .iter()
        .filter(|l| l.contains("loses the game"))
        .count();
    assert_eq!(losses, 1, "{:?}", queries::log_text(&s));
}

// ----- 703: turn-based actions -----------------------------------------------

/// Rules 703.1 / 703.1a / 703.3 / 703.4d: the draw step's draw is a
/// turn-based action: it doesn't use the stack and happens first as the
/// step begins; "at the beginning of your draw step" is a triggered
/// ability, put on the stack after the draw, together with the trigger
/// the draw itself caused.
#[test]
fn rule_703_1_the_draw_is_a_turn_based_action_before_triggers() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .permanent(
            P0,
            trigger_artifact(
                "Morning Bell",
                Trigger::step_begins(Step::Draw, Who::You),
                gain_life(PlayerRef::Controller, 1),
            ),
        )
        .permanent(
            P0,
            trigger_artifact(
                "Reader",
                Trigger::draws(Who::You, None),
                gain_life(PlayerRef::Controller, 2),
            ),
        )
        .build();
    let s = Scenario::new().unknown_library(P0, 3).add_to(&s);
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::Draw);
    assert_eq!(s.player(P0).hand.len(), 1, "the card was drawn");
    assert_eq!(s.stack.len(), 2, "both triggers, and not the draw");
    assert_eq!(s.priority, Some(P0));
}

/// Rules 703.4 / 703.4i / 703.4j: the declarations of attackers and of
/// blockers come as their steps begin, before anyone has priority.
#[test]
fn rule_703_4i_attackers_and_blockers_are_declared_as_the_steps_begin() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .permanent(P0, creature("Attacker", 2, 2))
        .permanent(P1, creature("Blocker", 2, 2))
        .build();
    let attacker = bf(&s, P0, "Attacker");
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::DeclareAttackers);
    assert_eq!(s.pending, Some(Decision::DeclareAttackers { player: P0 }));
    assert_eq!(s.priority, None);
    let s = attack(&s, P0, &[attacker], P1);
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::DeclareBlockers);
    assert_eq!(s.pending, Some(Decision::declare_blockers(P1)));
    assert_eq!(s.priority, None);
}

/// Rules 703.4k / 703.4m: as the combat damage step begins, the attacking
/// player announces how their creature's damage is assigned among its
/// blockers, then all combat damage is dealt at once: each blocker and the
/// attacker deal theirs, so all three die.
#[test]
fn rule_703_4k_damage_is_assigned_then_dealt_simultaneously() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Brute", 4, 4))
        .permanent(P1, creature("Guard A", 2, 2))
        .permanent(P1, creature("Guard B", 2, 2))
        .build();
    let brute = bf(&s, P0, "Brute");
    let a = bf(&s, P1, "Guard A");
    let b = bf(&s, P1, "Guard B");
    let s = attack(&s, P0, &[brute], P1);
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
                    attacker: brute,
                },
                BlockDeclaration {
                    blocker: b,
                    attacker: brute,
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert!(
        matches!(
            s.pending,
            Some(Decision::AssignCombatDamage { player: P0, .. })
        ),
        "{:?}",
        s.pending
    );
    let s = advance_until(&s, |s| {
        s.priority.is_some() && s.turn.step == Step::CombatDamage
    });
    assert!(s.find_in_graveyard_named(P0, "Brute").is_some());
    assert!(s.find_in_graveyard_named(P1, "Guard A").is_some());
    assert!(s.find_in_graveyard_named(P1, "Guard B").is_some());
}

/// Rule 703.4n: in the cleanup step only the active player discards down
/// to their maximum hand size.
#[test]
fn rule_703_4n_only_the_active_player_discards_in_cleanup() {
    let mut scenario = Scenario::new().step(Step::End);
    for i in 0..9 {
        scenario = scenario
            .card_in_hand(P0, creature(&format!("Mine {i}"), 1, 1))
            .card_in_hand(P1, creature(&format!("Theirs {i}"), 1, 1));
    }
    let s = scenario.build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::Cleanup);
    assert_eq!(
        s.pending,
        Some(Decision::Discard {
            player: P0,
            count: 2
        })
    );
    let two = s.player(P0).hand[..2].to_vec();
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: two,
        },
    );
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 9, "the other player keeps theirs");
}

/// Rule 703.4p: in the cleanup step damage is removed and "until end of
/// turn" effects end at the same time: a 2/2 with +2/+2 until end of turn
/// and 3 damage survives.
#[test]
fn rule_703_4p_damage_and_until_end_of_turn_effects_end_together() {
    let s = Scenario::new()
        .step(Step::End)
        .permanent(P0, creature("Survivor", 2, 2))
        .card_in_hand(
            P0,
            instant("Giant", vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
        )
        .card_in_hand(
            P0,
            instant("Burn", vec![TargetSpec::creature()], Effect::damage(3, 0)),
        )
        .build();
    let c = bf(&s, P0, "Survivor");
    let s = resolve_top(&cast_named(&s, P0, "Giant", vec![Target::Object(c)]));
    let s = resolve_top(&cast_named(&s, P0, "Burn", vec![Target::Object(c)]));
    assert_eq!(s.object(c).unwrap().damage, 3);
    let s = advance_until(&s, |s| s.turn.number == 2);
    let o = s.object(c).expect("survived the cleanup step");
    assert!(o.is_on_battlefield());
    assert_eq!(o.damage, 0);
    assert_eq!(s.toughness(c), Some(2));
}

/// Rules 703.4a-c: in the untap step permanents phase first, then the day
/// or night designation is checked, then the active player untaps: a
/// tapped creature that phased out comes back in its controller's untap
/// step and untaps in the same step; a turn in which its active player
/// cast no spells makes it night as the next untap step begins.
#[test]
fn rule_703_4a_phasing_then_day_night_then_untapping() {
    use mtg_engine::mechanics::day_night::DayNight;
    let s = Scenario::new()
        .day_night(DayNight::Day)
        .card_in_hand(
            P0,
            instant(
                "Vanish",
                vec![TargetSpec::creature()],
                Effect::phase_out(Objects::Target(0)),
            ),
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = Scenario::new()
        .permanent_tapped(P0, creature("Ghost", 2, 2))
        .add_to(&s);
    let ghost = bf(&s, P0, "Ghost");
    let s = resolve_top(&cast_named(&s, P0, "Vanish", vec![Target::Object(ghost)]));
    assert_eq!(s.object(ghost).unwrap().zone, Zone::PhasedOut);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(
        s.day_night,
        Some(DayNight::Day),
        "P0 cast a spell on turn 1"
    );
    assert_eq!(
        s.object(ghost).unwrap().zone,
        Zone::PhasedOut,
        "not P1's untap step"
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.day_night, Some(DayNight::Night), "703.4b: P1 cast none");
    let o = s.object(ghost).unwrap();
    assert!(o.is_on_battlefield(), "703.4a: phased in");
    assert!(!o.tapped, "703.4c: then untapped");
}

/// Rule 703.4q: unspent mana empties as each step and phase ends.
#[test]
fn rule_703_4q_mana_empties_as_each_step_ends() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = Scenario::new().unknown_library(P0, 2).add_to(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::Draw);
    assert!(s.player(P0).mana_pool.is_empty());
}

// ----- 704: state-based actions -----------------------------------------------

/// Rules 704.1 / 704.4 / 704.5f: a state-based action doesn't use the
/// stack, and a creature whose toughness is 0 only in the middle of a
/// resolution (-1/-1, then +1/+1) survives; one left at 0 is put into the
/// graveyard as soon as the spell has resolved, with nothing to respond to.
#[test]
fn rule_704_4_state_based_actions_ignore_the_middle_of_a_resolution() {
    let s = Scenario::new()
        .permanent(P0, creature("Wisp", 1, 1))
        .permanent(P0, creature("Mote", 1, 1))
        .card_in_hand(
            P0,
            instant(
                "Flicker of Doubt",
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::pump(0, -1, -1), Effect::pump(0, 1, 1)]),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Test Shrink",
                vec![TargetSpec::creature()],
                Effect::pump(0, -1, -1),
            ),
        )
        .build();
    let wisp = bf(&s, P0, "Wisp");
    let mote = bf(&s, P0, "Mote");
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Flicker of Doubt",
        vec![Target::Object(wisp)],
    ));
    assert!(s.object(wisp).is_some_and(|o| o.is_on_battlefield()));
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Test Shrink",
        vec![Target::Object(mote)],
    ));
    assert!(s.find_in_graveyard_named(P0, "Mote").is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.priority, Some(P0));
}

/// Rule 704.1a: "When you control no other creatures, sacrifice this" is
/// a triggered ability that watches the game state: it goes on the stack,
/// unlike a state-based action.
#[test]
fn rule_704_1a_a_state_trigger_uses_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[EMPEROR_CROCODILE])
        .permanent(P0, creature("Friend", 1, 1))
        .card_in_hand(
            P0,
            instant("Burn", vec![TargetSpec::creature()], Effect::damage(3, 0)),
        )
        .build();
    let friend = bf(&s, P0, "Friend");
    let s = resolve_top(&cast_named(&s, P0, "Burn", vec![Target::Object(friend)]));
    assert_eq!(s.stack.len(), 1, "the state trigger is on the stack");
    assert!(s.find_on_battlefield(P0, &EMPEROR_CROCODILE).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &EMPEROR_CROCODILE).is_some());
}

/// Rule 704.3: the state-based actions of one check happen at once (each
/// of two creatures dying together sees the other die), the check repeats
/// (an Aura on one of them follows), and only then are the waiting
/// triggers put on the stack, all together.
#[test]
fn rule_704_3_all_at_once_repeated_then_triggers() {
    let watcher = |name: &str| {
        creature(name, 1, 1).with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![],
                gain_life(PlayerRef::Controller, 1),
            )
            .with_text("Do it."),
        )
    };
    let aura_watch = trigger_artifact(
        "Aura Watch",
        Trigger::put_into_graveyard_from(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
            FilterZone::Battlefield,
        ),
        gain_life(PlayerRef::Controller, 10),
    );
    let aura = CardDefinition::aura(id("Bond"), "Bond", "{0}", ObjectFilter::creature());
    let s = Scenario::new()
        .permanent(P0, watcher("Twin A"))
        .permanent(P0, watcher("Twin B"))
        .permanent(P0, aura_watch)
        .card_in_hand(
            P0,
            instant(
                "Sweep",
                vec![],
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            ),
        )
        .build();
    let twin_a = bf(&s, P0, "Twin A");
    let s = Scenario::new().card_in_hand(P0, aura).add_to(&s);
    let s = resolve_top(&cast_named(&s, P0, "Bond", vec![Target::Object(twin_a)]));
    assert!(s.find_on_battlefield_named(P0, "Bond").is_some());
    let s = resolve_top(&cast_named(&s, P0, "Sweep", vec![]));
    assert!(s.find_in_graveyard_named(P0, "Twin A").is_some());
    assert!(s.find_in_graveyard_named(P0, "Twin B").is_some());
    assert!(s.find_in_graveyard_named(P0, "Bond").is_some());
    assert_eq!(
        s.stack.len(),
        3,
        "each twin saw the other die, and the Aura's trigger waited for them"
    );
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P0).life, 32);
}

/// A creature with deathtouch and "{0}: this deals 1 damage to target
/// creature."
fn deathtouch_pinger() -> CardDefinition {
    creature("Viper", 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            )
            .with_text("{0}: Ping."),
        )
}

/// Rule 704.5h: a creature dealt damage by a deathtouch source is
/// destroyed — so regeneration replaces it, and an indestructible creature
/// survives.
#[test]
fn rule_704_5h_deathtouch_damage_destroys_and_regeneration_replaces_it() {
    let s = Scenario::new()
        .permanent(P0, deathtouch_pinger())
        .permanent(P1, creature("Giant", 6, 6))
        .permanent(P1, creature("Troll", 6, 6))
        .permanent(
            P1,
            creature("Wall", 6, 6).with_keywords(&[Keyword::Indestructible]),
        )
        .card_in_hand(
            P0,
            instant(
                "Shield",
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            ),
        )
        .build();
    let viper = bf(&s, P0, "Viper");
    let troll = bf(&s, P1, "Troll");
    let s = resolve_top(&cast_named(&s, P0, "Shield", vec![Target::Object(troll)]));
    for name in ["Giant", "Troll", "Wall"] {
        let target = bf(&s, P1, name);
        let after = resolve_top(
            &activate(
                &s,
                P0,
                viper,
                ability_index(&s, viper, "Ping"),
                vec![Target::Object(target)],
                Payment::default(),
            )
            .unwrap(),
        );
        let on = after.find_on_battlefield_named(P1, name).is_some();
        assert_eq!(on, name != "Giant", "{name}");
        if name == "Troll" {
            assert!(after.object(troll).unwrap().tapped, "regenerated");
        }
    }
}

/// Rule 704.5h: "since the last time state-based actions were checked":
/// deathtouch damage an indestructible creature survived doesn't destroy
/// it at a later check, once it's lost indestructible.
#[test]
fn rule_704_5h_deathtouch_damage_counts_only_until_the_next_check() {
    let shelter = CardDefinition::enchantment(id("Shelter"), "Shelter", "{0}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, deathtouch_pinger())
        .permanent(P1, creature("Giant", 6, 6))
        .permanent(P1, shelter)
        .card_in_hand(
            P0,
            instant(
                "Shatter",
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let viper = bf(&s, P0, "Viper");
    let giant = bf(&s, P1, "Giant");
    let shelter = bf(&s, P1, "Shelter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            viper,
            ability_index(&s, viper, "Ping"),
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().is_on_battlefield());
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Shatter",
        vec![Target::Object(shelter)],
    ));
    assert!(s.find_in_graveyard_named(P1, "Shelter").is_some());
    assert!(
        s.object(giant).is_some_and(|o| o.is_on_battlefield()),
        "the deathtouch damage was before the last check"
    );
}

/// Rules 704.5f / 704.7: a creature with 0 toughness and lethal damage is
/// put into the graveyard once, by 704.5f, which regeneration can't
/// replace: it dies once.
#[test]
fn rule_704_5f_zero_toughness_isnt_regenerated_and_dies_once() {
    let s = Scenario::new()
        .permanent(P0, creature("Victim", 2, 2))
        .permanent(
            P0,
            trigger_artifact(
                "Mourner",
                Trigger::dies(ObjectFilter::creature()),
                gain_life(PlayerRef::Controller, 1),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Shield",
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Wither",
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::damage(2, 0), Effect::pump(0, -2, -2)]),
            ),
        )
        .build();
    let v = bf(&s, P0, "Victim");
    let s = resolve_top(&cast_named(&s, P0, "Shield", vec![Target::Object(v)]));
    let s = resolve_top(&cast_named(&s, P0, "Wither", vec![Target::Object(v)]));
    assert!(s.find_in_graveyard_named(P0, "Victim").is_some());
    assert_eq!(s.stack.len(), 1, "one death, one trigger");
}

/// Rules 704.5e / 707.10: a copy of a spell that leaves the stack ceases
/// to exist: it resolves into no graveyard, and a countered copy doesn't
/// go to one either.
#[test]
fn rule_704_5e_a_copy_of_a_spell_ceases_to_exist_off_the_stack() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Bolt",
                vec![TargetSpec::player()],
                lose_life(PlayerRef::Target(0), 3),
            ),
        )
        .card_in_hand(
            P0,
            instant("Echo", vec![TargetSpec::spell()], Effect::copy_spell(0)),
        )
        .card_in_hand(
            P0,
            instant("Echo Two", vec![TargetSpec::spell()], Effect::copy_spell(0)),
        )
        .card_in_hand(
            P0,
            instant("Negate", vec![TargetSpec::spell()], Effect::counter(0)),
        )
        .build();
    let s = cast_named(&s, P0, "Bolt", vec![Target::Player(P1)]);
    let bolt = s.stack[0].source_object();
    let s = cast_named(&s, P0, "Echo", vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2, "the copy is on the stack");
    let copy = s.stack[1].source_object();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(copy).is_none(), "the copy ceased to exist");
    let graveyard: Vec<String> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(graveyard, ["Echo"]);
    // A second copy, countered.
    let s = cast_named(&s, P0, "Echo Two", vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let copy = s.stack[1].source_object();
    let s = cast_named(&s, P0, "Negate", vec![Target::Object(copy)]);
    let s = resolve_top(&s);
    assert!(
        s.object(copy).is_none(),
        "the countered copy ceased to exist"
    );
    assert_eq!(s.player(P0).graveyard.len(), 3, "Echo, Echo Two, Negate");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14, "the original resolves");
}

/// Rules 704.5q / 704.8 (the rule's own example, Young Wolf): a 1/1 with
/// undying, one +1/+1 counter and three -1/-1 counters dies; as it last
/// existed it had a +1/+1 counter (the counters annihilated in the same
/// check), so undying doesn't return it.
#[test]
fn rule_704_8_last_known_information_is_from_before_the_check() {
    let wolf = creature("Young Wolf", 1, 1).with_ability(Ability::undying());
    let s = Scenario::new()
        .permanent(P0, wolf)
        .counters(P0, &id("Young Wolf"), CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(
            P0,
            instant(
                "Wither",
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(3),
                },
            ),
        )
        .build();
    let w = bf(&s, P0, "Young Wolf");
    let s = resolve_top(&cast_named(&s, P0, "Wither", vec![Target::Object(w)]));
    assert!(s.find_in_graveyard_named(P0, "Young Wolf").is_some());
    assert!(s.stack.is_empty(), "undying didn't trigger: {:?}", s.stack);
}

/// Rule 704.5q: +1/+1 and -1/-1 counters annihilate, the smaller number
/// of each, leaving the rest.
#[test]
fn rule_704_5q_counters_annihilate_pairwise() {
    let s = Scenario::new()
        .permanent(P0, creature("Mixed", 2, 2))
        .counters(P0, &id("Mixed"), CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &id("Mixed"), CounterKind::MinusOneMinusOne, 2)
        .build();
    let m = bf(&s, P0, "Mixed");
    let s = act(&s, GameAction::pass(P0));
    let o = s.object(m).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 0);
    assert_eq!(o.counter(&CounterKind::MinusOneMinusOne), 1);
    assert_eq!(s.toughness(m), Some(1));
}

/// Rule 704.5w: a battle that isn't a Siege with defense 0 is put into its
/// owner's graveyard.
#[test]
fn rule_704_5w_a_non_siege_battle_with_zero_defense_goes() {
    let battle = CardDefinition::battle(id("Skirmish"), "Skirmish", "{0}", &[], 0);
    let s = Scenario::new().card_in_hand(P0, battle).build();
    let s = resolve_top(&cast_named(&s, P0, "Skirmish", vec![]));
    assert!(s.find_on_battlefield_named(P0, "Skirmish").is_none());
    assert!(s.find_in_graveyard_named(P0, "Skirmish").is_some());
}

/// Rules 704.5b / 101.1: "attempted to draw a card from a library with no
/// cards in it since the last time state-based actions were checked": a
/// player who did while they couldn't lose the game doesn't lose for it
/// once that effect is gone (Platinum Angel's ruling), only for a new
/// attempt.
#[test]
fn rule_704_5b_an_empty_library_draw_counts_only_until_the_next_check() {
    let eternal = CardDefinition::enchantment(id("Eternal"), "Eternal", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()));
    let s = Scenario::new()
        .permanent(P0, eternal)
        .card_in_hand(
            P0,
            instant("Test Peek", vec![], draw(PlayerRef::Controller, 1)),
        )
        .card_in_hand(
            P0,
            instant("Test Peek Again", vec![], draw(PlayerRef::Controller, 1)),
        )
        .card_in_hand(
            P0,
            instant(
                "Shatter",
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let eternal = bf(&s, P0, "Eternal");
    let s = resolve_top(&cast_named(&s, P0, "Test Peek", vec![]));
    assert!(s.player(P0).in_game(), "can't lose");
    let s = resolve_top(&cast_named(
        &s,
        P0,
        "Shatter",
        vec![Target::Object(eternal)],
    ));
    assert!(s.player(P0).in_game(), "the draw was before the last check");
    let s = resolve_top(&cast_named(&s, P0, "Test Peek Again", vec![]));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

/// Rule 704.2: no player controls a state-based action: a creature put
/// into the graveyard for 0 toughness dies, but nobody sacrificed it.
#[test]
fn rule_704_2_a_state_based_action_is_nobodys_sacrifice() {
    let s = Scenario::new()
        .permanent(P0, creature("Fading", 1, 1))
        .permanent(
            P0,
            trigger_artifact(
                "Altar",
                Trigger::sacrificed(ObjectFilter::creature()),
                gain_life(PlayerRef::Controller, 5),
            ),
        )
        .permanent(
            P0,
            trigger_artifact(
                "Mourner",
                Trigger::dies(ObjectFilter::creature()),
                gain_life(PlayerRef::Controller, 1),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Test Shrink",
                vec![TargetSpec::creature()],
                Effect::pump(0, -1, -1),
            ),
        )
        .build();
    let c = bf(&s, P0, "Fading");
    let s = resolve_top(&cast_named(&s, P0, "Test Shrink", vec![Target::Object(c)]));
    assert!(s.find_in_graveyard_named(P0, "Fading").is_some());
    assert_eq!(s.stack.len(), 1, "it died; no sacrifice trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 703.2: no player controls a turn-based action: the active
/// player's cleanup discard isn't caused by an opponent, so "spells and
/// abilities your opponents control can't cause you to discard" doesn't
/// stop it.
#[test]
fn rule_703_2_a_turn_based_action_is_nobodys_effect() {
    let steadfast = CardDefinition::enchantment(id("Steadfast"), "Steadfast", "{0}").with_ability(
        Ability::Static(StaticAbility::opponents_cant_cause_you_to(true, false)),
    );
    let mut scenario = Scenario::new().step(Step::End).permanent(P0, steadfast);
    for i in 0..8 {
        scenario = scenario.card_in_hand(P0, creature(&format!("Card {i}"), 1, 1));
    }
    let s = scenario.build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(
        s.pending,
        Some(Decision::Discard {
            player: P0,
            count: 1
        })
    );
}

/// Rules 104.2b / 104.3e / 101.1: "you can't lose the game" alone (Lich's
/// Mastery) stops 0 life and "you lose the game", but an opponent's "you
/// win the game" still ends the game ("your opponents can still win the
/// game if an effect says so"); "your opponents can't win the game" stops
/// that.
#[test]
fn rule_104_2b_you_cant_lose_doesnt_stop_an_opponent_winning() {
    let undying = CardDefinition::enchantment(id("Undying"), "Undying", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_lose(Who::You)));
    let eternal = CardDefinition::enchantment(id("Eternal"), "Eternal", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()));
    let triumph = instant("Triumph", vec![], Effect::win_the_game());
    let doom = instant(
        "Doom",
        vec![],
        Effect::LoseGame {
            player: PlayerRef::EachOpponent,
        },
    );
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = Scenario::new()
        .permanent(P1, undying.clone())
        .card_in_hand(P0, triumph.clone())
        .card_in_hand(P0, doom.clone())
        .life(P1, 0)
        .build();
    let s = cast_named(&s, "Doom");
    assert!(
        s.player(P1).in_game(),
        "can't lose: 0 life, nor 'loses the game'"
    );
    let s = cast_named(&s, "Triumph");
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });

    let s = Scenario::new()
        .permanent(P1, eternal)
        .card_in_hand(P0, triumph)
        .build();
    let s = cast_named(&s, "Triumph");
    assert_eq!(s.status, GameStatus::InProgress, "opponents can't win");
}
