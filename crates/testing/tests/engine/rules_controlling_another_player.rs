//! Controlling another player (rule 724): who makes the choices, what they
//! see, and how long it lasts.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::card::*;
use mtg_engine::effect::*;
use mtg_engine::queries;
use mtg_engine::state::{DelayedAt, EffectChoice};
use mtg_engine::target::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// "You control target player during [`during`]."
fn control(name: &str, during: ForAsLongAs) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(
        vec![TargetSpec::player()],
        Effect::control_player(0, during),
    )
}

fn next_turn(name: &str) -> CardDefinition {
    control(name, ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)))
}

fn next_combat(name: &str) -> CardDefinition {
    control(
        name,
        ForAsLongAs::DuringNextCombatPhase(PlayerRef::Target(0)),
    )
}

/// An instant with no targets.
fn does(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

fn table() -> Scenario {
    Scenario::new()
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
}

/// `player` casts the card of that name from their hand, and it resolves.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    resolve_top(&cast_from(s, player, card, targets, Payment::from_pool()).unwrap())
}

fn on(player: PlayerId) -> Vec<Target> {
    vec![Target::Player(player)]
}

fn at(turn: u32, step: Step) -> impl Fn(&GameState) -> bool {
    move |s| s.turn.number == turn && s.turn.step == step
}

/// Rules 724.1 / 724.3 / 724.5 / 724.8: control applies during the next turn
/// that player takes and no other, they stay the active player with their
/// own priority, and the other player goes on making their own choices.
#[test]
fn control_applies_during_that_players_next_turn() {
    let s = table().card_in_hand(P0, next_turn("Grip")).build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    assert_eq!(s.decides_for(P1), P1, "not during this turn");
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert_eq!(s.turn.active_player, P1);
    assert_eq!(s.priority, Some(P1), "the controlled player has priority");
    assert_eq!(s.decides_for(P1), P0);
    assert_eq!(s.decides_for(P0), P0);
    let s = advance_until(&s, at(2, Step::End));
    assert_eq!(s.decides_for(P1), P0);
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert_eq!(s.decides_for(P1), P1);
    let s = advance_until(&s, at(4, Step::Upkeep));
    assert_eq!(s.decides_for(P1), P1, "only their next turn");
}

/// Rule 724.1: the effect doesn't end until the beginning of the next turn:
/// the controller chooses the discard to hand size (514.1).
#[test]
fn control_lasts_through_the_cleanup_step() {
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .hand(P1, &[BEAR_CUB; 8])
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, |s| matches!(s.pending, Some(Decision::Discard { .. })));
    assert_eq!((s.turn.number, s.turn.step), (2, Step::Cleanup));
    let request = queries::request(&s).unwrap();
    assert_eq!((request.player, request.decided_by), (P1, Some(P0)));
}

/// Rule 514.3a: and in a cleanup step where players get priority, after the
/// "this turn" effects have ended (514.2).
#[test]
fn control_lasts_while_players_have_priority_in_cleanup() {
    let late = does(
        "Late",
        Effect::delayed(DelayedAt::NextCleanup, Effect::gain_life(1)),
    );
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P1, late)
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    let s = cast_named(&s, P1, "Late", vec![]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Cleanup && s.priority == Some(P1)
    });
    assert_eq!(s.decides_for(P1), P0);
}

/// Rule 724.1b: a skipped turn isn't the one: control waits for the next
/// turn they actually take.
#[test]
fn control_waits_for_a_turn_actually_taken() {
    let skip = does(
        "Skip",
        Effect::SkipTurns {
            player: PlayerRef::EachOpponent,
            count: Amount::Fixed(1),
        },
    );
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P0, skip)
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = cast_named(&s, P0, "Skip", vec![]);
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert_eq!((s.turn.active_player, s.decides_for(P1)), (P0, P1));
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert_eq!((s.turn.active_player, s.decides_for(P1)), (P1, P0));
}

/// Rules 724.1a / 724.9: the last effect created is the one that works, even
/// one that gives a player control of themselves.
#[test]
fn the_last_effect_created_is_the_one_that_works() {
    let position = || {
        table()
            .card_in_hand(P0, next_turn("Grip"))
            .card_in_hand(P1, next_turn("Own Grip"))
            .build()
    };
    let grip = |s: &GameState| cast_named(s, P0, "Grip", on(P1));
    let own = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        cast_named(&s, P1, "Own Grip", on(P1))
    };
    let s = advance_until(&own(&grip(&position())), at(2, Step::Upkeep));
    assert_eq!(s.decides_for(P1), P1);
    let s = advance_until(&grip(&own(&position())), at(2, Step::Upkeep));
    assert_eq!(s.decides_for(P1), P0);
}

/// Rules 724.1a / 500.8: control during the next combat phase, created after
/// control during the turn, works for that phase; the other works around it.
#[test]
fn effects_overlap_only_while_both_apply() {
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P1, next_combat("Own Fight"))
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Own Fight", on(P1));
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    assert_eq!(s.decides_for(P1), P0);
    let s = advance_until(&s, at(2, Step::BeginningOfCombat));
    assert_eq!(s.decides_for(P1), P1);
    let s = advance_until(&s, at(2, Step::PostcombatMain));
    assert_eq!(s.decides_for(P1), P0);
}

/// Rules 500.8 / 511.2: control during the next combat phase, all of it.
#[test]
fn control_during_the_next_combat_phase() {
    let s = table().card_in_hand(P0, next_combat("Fight")).build();
    let s = cast_named(&s, P0, "Fight", on(P1));
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    assert_eq!(s.decides_for(P1), P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let request = queries::request(&s).unwrap();
    assert_eq!((request.player, request.decided_by), (P1, Some(P0)));
    let s = advance_until(&s, at(2, Step::PostcombatMain));
    assert_eq!(s.decides_for(P1), P1);
}

/// Rule 725.1: ending the turn ends its combat phase, and the control that
/// lasted through it.
#[test]
fn control_of_a_combat_phase_ends_when_the_turn_is_ended() {
    let s = table()
        .card_in_hand(P0, next_combat("Fight"))
        .card_in_hand(P1, does("Stop", Effect::EndTheTurn))
        .build();
    let s = cast_named(&s, P0, "Fight", on(P1));
    let s = advance_until(&s, at(2, Step::BeginningOfCombat));
    assert_eq!(s.decides_for(P1), P0);
    let s = cast_named(&s, P1, "Stop", vec![]);
    assert_eq!(s.decides_for(P1), P1);
}

/// Rule 724.4: the controller sees that player's hand and face-down
/// creatures, and the library cards an effect lets that player look at,
/// while the control lasts.
#[test]
fn the_controller_sees_what_that_player_sees() {
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P1, does("Peek", Effect::Scry(Amount::Fixed(1))))
        .hand(P1, &[SHOCK])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P1, &[ORNITHOPTER, BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_named(&s, P0, "Grip", on(P1));
    assert!(!s.visible_to(shock, P0));
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    assert!(s.visible_to(shock, P0));
    assert_eq!(s.view_for(P0).object(shock).unwrap().card.name, "Shock");
    assert!(!s.visible_to(bolt, P1), "and not the other way round");
    let peek = s.find_in_hand_named(P1, "Peek").unwrap();
    let top = s.player(P1).library[0];
    assert!(!s.visible_to(top, P0), "nobody may look at it");
    let s = resolve_top(&cast_from(&s, P1, peek, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_some());
    assert!(s.visible_to(top, P0));
    let seen = queries::request_for(&s, Some(P0)).unwrap();
    assert_eq!((seen.player, seen.decided_by), (P1, Some(P0)));
    let s = keep_all(&s);
    assert!(!s.visible_to(top, P0));
    assert!(s.knows(top, P0) && s.knows(top, P1), "both remember it");
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert!(!s.visible_to(shock, P0), "control has ended");
}

/// Rules 724.4 / 400.11b: the controller doesn't see that player's cards
/// outside the game, and can't have them choose one.
#[test]
fn cards_outside_the_game_stay_hidden_and_cant_be_chosen() {
    let wish = || {
        does(
            "Wish",
            Effect::FromOutsideGame {
                filter: ObjectFilter::card_outside_the_game(),
                to: CardDestination::Hand,
                or_choose: None,
                count: 1,
            },
        )
    };
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P1, wish())
        .card_in_hand(P1, wish())
        .sideboard(P1, &[SHOCK])
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let asked = act(&s, GameAction::pass(P0));
    let asked = cast_named(&asked, P1, "Wish", vec![]);
    assert!(asked.pending.is_some(), "they may, on their own");
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    assert_ne!(s.view_for(P0).player(P1).sideboard[0].name, "Shock");
    let s = cast_named(&s, P1, "Wish", vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).sideboard.len(), 1);
}

/// Rules 724.6 / 104.3a: the controlled player can still concede.
#[test]
fn a_controlled_player_can_concede() {
    let s = table().card_in_hand(P0, next_turn("Grip")).build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, at(2, Step::Upkeep));
    let s = act(&s, GameAction::Concede { player: P1 });
    assert!(s.is_finished());
    assert_eq!(s.player(P0).status, PlayerStatus::Won);
}

/// Rule 724.5a: that player's cards and mana pay their costs, nothing of the
/// controller's.
#[test]
fn only_that_players_resources_pay_their_costs() {
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let with = |land: ObjectId| cast_from(&s, P1, shock, on(P1), Payment::tap(&[land]));
    assert!(with(bf(&s, P0, &MOUNTAIN)).is_err());
    let s = resolve_top(&with(bf(&s, P1, &MOUNTAIN)).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// Rule 500.7: "after that turn, that player takes an extra turn", once for
/// each effect; an extra turn made during it comes first.
#[test]
fn an_extra_turn_after_the_next_one() {
    let grant = |name: &str| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::player()],
            Effect::ExtraTurnAfterNextTurn(PlayerRef::Target(0)),
        )
    };
    let s = table()
        .card_in_hand(P0, grant("Later"))
        .card_in_hand(P0, grant("Later Too"))
        .card_in_hand(P0, next_turn("Grip"))
        .build();
    let s = cast_named(&s, P0, "Later", on(P1));
    let s = cast_named(&s, P0, "Later Too", on(P1));
    let s = cast_named(&s, P0, "Grip", on(P1));
    assert!(s.turn.extra_turns.is_empty(), "not after this turn");
    let mut players = vec![];
    let mut now = s;
    for turn in 2..=6 {
        now = advance_until(&now, at(turn, Step::Upkeep));
        players.push((now.turn.active_player, now.decides_for(P1)));
    }
    assert_eq!(
        players,
        [(P1, P0), (P1, P1), (P1, P1), (P0, P1), (P1, P1)],
        "their turn, controlled, then two extra turns, then the usual order"
    );
}

/// Rule 614.10a: the extra turn comes after the turn they actually take.
#[test]
fn an_extra_turn_after_a_skipped_turn_waits() {
    let s = table()
        .card_in_hand(
            P0,
            does(
                "Later",
                Effect::ExtraTurnAfterNextTurn(PlayerRef::EachOpponent),
            ),
        )
        .card_in_hand(
            P0,
            does(
                "Skip",
                Effect::SkipTurns {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Later", vec![]);
    let s = cast_named(&s, P0, "Skip", vec![]);
    let mut now = s;
    let mut players = vec![];
    for turn in 2..=5 {
        now = advance_until(&now, at(turn, Step::Upkeep));
        players.push(now.turn.active_player);
    }
    assert_eq!(players, [P0, P1, P1, P0]);
}

/// What the client shows: who decides, on the turn and the request, and the
/// effect before and while it applies.
#[test]
fn the_client_is_told_who_decides() {
    let s = table().card_in_hand(P0, next_turn("Grip")).build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let words = |s: &GameState, viewer: PlayerId| {
        queries::effects_view(s, Some(viewer))
            .into_iter()
            .map(|e| e.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(&s, P0),
        ["You control your opponent during your opponent's next turn."]
    );
    assert!(queries::turn_view(&s).controlled_players.is_empty());
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert_eq!(words(&s, P1), ["Your opponent controls you this turn."]);
    let shown = queries::turn_view_for(&s, Some(P0)).controlled_players;
    assert_eq!(shown.len(), 1);
    assert_eq!((shown[0].player, shown[0].decided_by), (P1, P0));
    assert_eq!(shown[0].label, "You make your opponent's decisions");
    let shown = queries::turn_view_for(&s, Some(P1)).controlled_players;
    assert_eq!(shown[0].label, "Your opponent makes your decisions");
}

/// "Look at target opponent's hand and choose a card from it. You control
/// that player until this spell finishes resolving. The player plays that
/// card if able. While doing so, the player can activate mana abilities only
/// if they're from lands that player controls and only if mana they produce
/// is spent to ... play that card. If the chosen card is cast as a spell,
/// you control the player while that spell is resolving."
fn command() -> CardDefinition {
    does_to_opponent(
        "Command",
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("chosen"),
            Effect::control_player(0, ForAsLongAs::ThisResolution),
            Effect::PlayIfAble {
                what: Objects::named("chosen"),
                player: PlayerRef::Target(0),
                free: false,
                optional: false,
                mana_from: Some(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            },
            Effect::control_player(0, ForAsLongAs::WhileItResolves(Objects::CastThisWay)),
        ]),
    )
}

fn does_to_opponent(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}")
        .spell(vec![TargetSpec::opponent()], effect)
}

/// P0 casts Command and chooses P1's `card`.
fn commanded(s: &GameState, card: OracleId) -> GameState {
    let s = cast_named(s, P0, "Command", on(P1));
    let card = s.find_in_hand(P1, &card).unwrap();
    if s.pending.is_some() {
        choose(&s, P0, vec![card])
    } else {
        s
    }
}

fn play_choice(s: &GameState) -> Option<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::CastIfAble { card, .. },
        }) => Some(*card),
        _ => None,
    }
}

fn paying(sources: &[ObjectId]) -> Payment {
    Payment {
        mana_sources: sources
            .iter()
            .map(|id| ManaSource::new(*id, 0, None))
            .collect(),
        ..Payment::default()
    }
}

/// Rules 701.18b / 724.5: the player controlling them has them cast the
/// chosen card, paying with their own lands, and it must be cast if it can
/// be; they're controlled while that spell resolves, not in between.
#[test]
fn a_forced_spell_is_cast_and_resolves_under_control() {
    let s = table()
        .card_in_hand(P0, command())
        .hand(P1, &[MIND_ROT, BEAR_CUB])
        .hand(P0, &[BEAR_CUB; 3])
        .battlefield(P1, &[SWAMP; 3])
        .build();
    let s = commanded(&s, MIND_ROT);
    let card = play_choice(&s).expect("P1 is to play it");
    let request = queries::request(&s).unwrap();
    assert_eq!((request.player, request.decided_by), (P1, Some(P0)));
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P1,
                option: 0
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "it can be cast, so it must be"
    );
    let found = queries::cast_action(&s, card, false, None).unwrap();
    let s = apply(&s, found, &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(
        s.decides_for(P1),
        P1,
        "the first spell has finished resolving"
    );
}

/// Rule 611.2a: "while that spell is resolving".
#[test]
fn control_lasts_while_the_forced_spell_resolves() {
    let s = table()
        .card_in_hand(P0, command())
        .card_in_hand(
            P1,
            CardDefinition::instant(OracleId::new("Shed"), "Shed", "{0}").spell(
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::Fixed(1)),
                    },
                    Effect::gain_life(1),
                ]),
            ),
        )
        .hand(P1, &[BEAR_CUB, FOREST])
        .build();
    let s = commanded(&s, OracleId::new("Shed"));
    let card = play_choice(&s).unwrap();
    let s = cast_from(&s, P1, card, vec![], Payment::default()).unwrap();
    assert_eq!(s.decides_for(P1), P1);
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "a card to discard");
    assert_eq!(s.decides_for(P1), P0);
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert!(s.pending.is_none());
    assert_eq!(s.decides_for(P1), P1);
    assert!(s.continuous_effects.is_empty());
}

/// Rule 611.2a: a spell that leaves the stack without resolving ends it.
#[test]
fn control_ends_with_a_countered_spell() {
    let s = table()
        .card_in_hand(P0, command())
        .hand(P0, &[COUNTERSPELL])
        .mana(P0, mana::ManaType::Blue, 2)
        .hand(P1, &[LLANOWAR_ELVES])
        .battlefield(P1, &[FOREST])
        .build();
    let s = commanded(&s, LLANOWAR_ELVES);
    let card = play_choice(&s).unwrap();
    let s = act(&s, queries::cast_action(&s, card, false, None).unwrap());
    let elves = s.stack[0].source_object();
    let counter = s.find_in_hand(P0, &COUNTERSPELL).unwrap();
    let s = cast_from(
        &s,
        P0,
        counter,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert!(s.continuous_effects.is_empty());
}

/// The mana for it comes only from lands that player controls, and only as
/// much as is spent on it.
#[test]
fn forced_mana_comes_from_lands_and_is_all_spent() {
    let position = |lands: &[OracleId]| {
        let s = table()
            .card_in_hand(P0, command())
            .hand(P1, &[LLANOWAR_ELVES])
            .battlefield(P1, lands)
            .battlefield(P1, &[BIRDS_OF_PARADISE])
            .build();
        commanded(&s, LLANOWAR_ELVES)
    };
    // The creature's mana can't pay, so nothing can: they may only decline.
    let s = position(&[]);
    let card = play_choice(&s).unwrap();
    let birds = s.find_on_battlefield(P1, &BIRDS_OF_PARADISE).unwrap();
    let bird = Payment {
        mana_sources: vec![ManaSource::new(birds, 1, Some(mana::ManaType::Green))],
        ..Payment::default()
    };
    let refused = cast_from(&s, P1, card, vec![], bird).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "cannot pay the cost: only mana abilities of lands you control can be activated for it"
    );
    assert!(queries::mana_sources(&s, P1).is_empty());
    assert!(!queries::pending_cast(&s).unwrap().required);
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());

    // Two lands for one mana leave some unspent.
    let s = position(&[FOREST, FOREST]);
    let card = play_choice(&s).unwrap();
    let lands: Vec<ObjectId> = queries::mana_sources(&s, P1)
        .iter()
        .map(|m| m.object)
        .collect();
    assert_eq!(lands.len(), 2);
    let refused = cast_from(&s, P1, card, vec![], paying(&lands)).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "cannot pay the cost: the mana those abilities produce must all be spent on it"
    );
    cast_from(&s, P1, card, vec![], paying(&lands[..1])).unwrap();
}

/// Rules 701.18b / 305.2-305.3: a land is played as one of their land plays,
/// so only on their turn, with one left, and unless they can't.
#[test]
fn a_forced_land_is_played_only_when_it_can_be() {
    let forced = |their_turn: bool, scenario: Scenario| {
        let s = scenario
            .active_player(if their_turn { P1 } else { P0 })
            .card_in_hand(P0, command())
            .hand(P1, &[FOREST])
            .build();
        let s = if their_turn {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let s = commanded(&s, FOREST);
        assert!(s.pending.is_none());
        s
    };
    let s = forced(true, table());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P1), 1);
    assert!(s.continuous_effects.is_empty(), "no spell to control");

    let s = forced(false, table());
    assert!(s.find_in_hand(P1, &FOREST).is_some(), "not on P0's turn");

    let no_lands = CardDefinition::enchantment(OracleId::new("Barren"), "Barren", "{1}")
        .with_ability(Ability::Static(StaticAbility::CantPlayLands {
            players: mtg_engine::ability::Who::Any,
            from: None,
            lands: None,
        }));
    let s = forced(true, table().permanent(P0, no_lands));
    assert!(
        s.find_in_hand(P1, &FOREST).is_some(),
        "players can't play lands"
    );
}

/// Rule 701.18b: "whichever is appropriate": a land with an Adventure
/// (716.3d) is played as either.
#[test]
fn a_forced_card_is_played_as_a_land_or_a_spell() {
    let s = table()
        .active_player(P1)
        .card_in_hand(P0, command())
        .hand(P1, &[MIDGAR_CITY_OF_MAKO_REACTOR_RAID])
        .battlefield(P1, &[SWAMP; 3])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = commanded(&s, MIDGAR_CITY_OF_MAKO_REACTOR_RAID);
    let card = play_choice(&s).unwrap();
    let cast = queries::pending_cast(&s).unwrap();
    assert_eq!((cast.playable_lands, cast.required), (vec![card], true));
    let words = queries::pending_description(&s).unwrap();
    assert_eq!(words.text, "Play Midgar, City of Mako");
    assert_eq!(
        words.detail.unwrap(),
        "It must be played if able. Only mana abilities of lands you control can be \
         activated for it, and only as much as it takes."
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P1,
                option: 0
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(&s, GameAction::play_land(P1, card).build());
    assert!(
        s.find_on_battlefield(P1, &MIDGAR_CITY_OF_MAKO_REACTOR_RAID)
            .is_some()
    );
    assert!(s.pending.is_none());
}

/// A controlled player's own control of the player controlling them: the
/// earlier control's holder decides for both.
#[test]
fn a_controlled_player_who_takes_control_is_still_controlled() {
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P1, command())
        .hand(P0, &[FOREST, LLANOWAR_ELVES])
        .battlefield(P0, &[FOREST])
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    let s = cast_named(&s, P1, "Command", on(P0));
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(
        s.decides_for(P1),
        P0,
        "P0 chooses from their own hand for P1"
    );
    let s = choose(&s, P1, vec![elves]);
    assert!(s.pending.is_some());
    assert_eq!(s.decides_for(P0), P0);
    assert_eq!(s.decides_for(P1), P0);
}

/// Rules 117.3d / 724.5: passing is the controlling player's choice: a
/// player who passes automatically still gets to act on the turns someone
/// else plays for them, and one who doesn't isn't passed for.
#[test]
fn automatic_passes_are_the_deciding_players() {
    let s = table()
        .step(Step::End)
        .card_in_hand(P0, next_turn("Grip"))
        .build();
    let s = cast_named(&s, P0, "Grip", on(P1));
    let pass = |s: &GameState, player: PlayerId, auto: PlayerId| {
        apply(s, GameAction::pass(player), &ApplyFlags::auto_pass(&[auto])).unwrap()
    };
    let now = pass(&s, P0, P1);
    assert_eq!(
        (now.turn.number, now.turn.step, now.priority),
        (2, Step::Upkeep, Some(P1)),
        "P1 doesn't pass on the turn P0 plays for them"
    );
    let now = pass(&now, P1, P0);
    assert!(matches!(
        now.pending,
        Some(Decision::DeclareAttackers { player: P1 })
    ));
    assert_eq!(now.turn.number, 2, "P0 passes for both of them");
}

/// Rules 724.5 / 724.6 / 117.1: who acts, who decides for them, and whose
/// actions each person may send; conceding stays each player's own.
#[test]
fn who_acts_and_who_may_send_an_action() {
    let s = table().card_in_hand(P0, next_turn("Grip")).build();
    let who = |s: &GameState| queries::acting(s).map(|a| (a.player, a.decided_by));
    let may = |s: &GameState, sender, action: GameAction| queries::may_send(s, sender, &action);
    assert_eq!(who(&s), Some((P0, P0)));
    assert!(may(&s, P0, GameAction::pass(P0)));
    assert!(!may(&s, P1, GameAction::pass(P0)) && !may(&s, P0, GameAction::pass(P1)));
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert_eq!(who(&s), Some((P1, P0)));
    let pass = GameAction::pass(P1);
    let ordered = GameAction::WithReplacementOrder {
        action: Box::new(GameAction::Concede { player: P1 }),
        replacement_order: vec![],
    };
    assert!(may(&s, P0, pass.clone()) && !may(&s, P1, pass));
    assert!(may(&s, P0, GameAction::pass(P0)));
    for concede in [GameAction::Concede { player: P1 }, ordered] {
        assert!(may(&s, P1, concede.clone()) && !may(&s, P0, concede));
    }
    let s = act(&s, GameAction::Concede { player: P1 });
    assert_eq!(who(&s), None);
}

/// Rules 724.4 / 708.5: the controller sees that player's face-down
/// creatures, which nobody else may look at.
#[test]
fn the_controller_sees_face_down_creatures() {
    let cloak = does("Cloak", Effect::cloak_top(1));
    let s = table()
        .card_in_hand(P0, next_turn("Grip"))
        .card_in_hand(P1, cloak)
        .library(P1, &[ORNITHOPTER, BEAR_CUB, BEAR_CUB])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Cloak", vec![]);
    let hidden = s.battlefield[0];
    assert!(s.visible_to(hidden, P1) && !s.visible_to(hidden, P0));
    let s = cast_named(&s, P0, "Grip", on(P1));
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert!(s.visible_to(hidden, P0));
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert!(!s.visible_to(hidden, P0));
}
