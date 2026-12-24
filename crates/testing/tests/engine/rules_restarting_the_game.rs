//! Restarting the game (rules 104.6, 728): `Effect::RestartGame`, Karn
//! Liberated's "Restart the game, leaving in exile all non-Aura permanent
//! cards exiled with Karn. Then put those cards onto the battlefield under
//! your control."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "{0}: Exile target permanent" (exiled with this) and "{0}: Restart the
/// game, leaving in exile all cards exiled with this. Then put those cards
/// onto the battlefield under your control."
fn restarter() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-restarter"), "Test Restarter", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::permanent()],
            Effect::ExileWithSource(Objects::Target(0)),
        ))
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::restart_game(
                ObjectFilter::card_in_exile().exiled_with_source(),
                Effect::put_onto_battlefield(Objects::named("kept")),
            ),
        ))
}

/// "When this creature enters, you gain 3 life."
fn herald() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-herald"),
        "Test Herald",
        "{1}",
        &["Human"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}

/// The position: on P1's turn, P0 (at 7 life, a Forest in their graveyard,
/// an Island in hand; P1 has a Soldier token) exiles P1's Test Herald with the Restarter, then
/// restarts the game.
fn restarted() -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, restarter())
        .permanent(P1, herald())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1),
        )
        .graveyard(P0, &[FOREST])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST; 8])
        .library(P1, &[ISLAND; 8])
        .life(P0, 7)
        .build();
    let restarter = s.find_on_battlefield_named(P0, "Test Restarter").unwrap();
    let herald = s.find_on_battlefield_named(P1, "Test Herald").unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            restarter,
            0,
            vec![Target::Object(herald)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 1);
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, restarter, 1, vec![], Payment::default()).unwrap();
    resolve_top(&s)
}

/// Rules 104.1 / 728.1 / 728.1a / 728.2 / 103.4 / 103.5: the game ends and
/// a new one begins with opening hands: everyone at their starting life,
/// every card involved in the old game (from the battlefield, graveyard,
/// hand and library, not tokens) in its owner's deck, the restarting player starting;
/// the card left in exile stays there.
#[test]
fn rule_728_1_the_game_restarts_with_every_card_and_its_starting_player() {
    let s = restarted();
    assert_eq!(s.status, GameStatus::Mulligans);
    assert_eq!(s.turn.active_player, P0, "728.1a: the restarting player");
    assert_eq!(s.pending, Some(Decision::Mulligan { player: P0 }));
    assert!(s.stack.is_empty());
    for p in [P0, P1] {
        assert_eq!(s.player(p).life, 20);
        assert_eq!(s.player(p).hand.len(), 7, "an opening hand");
        assert!(s.player(p).graveyard.is_empty());
    }
    assert!(s.battlefield.is_empty());
    // P0: the Restarter, the Forest from the graveyard, the Island in hand
    // and eight library cards; P1: the Bears and eight library cards (a
    // token isn't a card, 111.7).
    let cards = |p: PlayerId| s.player(p).hand.len() + s.player(p).library.len();
    assert_eq!(cards(P0), 11);
    assert_eq!(cards(P1), 9);
    assert_eq!(s.exile.len(), 1);
    let herald = s.object(s.exile[0]).unwrap();
    assert_eq!(herald.card.name, "Test Herald");
    assert_eq!(herald.owner, P1, "728.2: ownership doesn't change");
}

/// Rules 728.4 / 302.6 / 603.3: once the pregame procedure is done, the
/// effect finishes resolving before the first turn's untap step: the card
/// left in exile enters under the restarting player's control, controlled
/// since the turn began (it can attack), and its enters trigger goes on the
/// stack the first time a player gets priority, in the upkeep.
#[test]
fn rule_728_4_the_effect_finishes_before_the_first_untap_step() {
    let s = restarted();
    let s = act(&s, GameAction::KeepHand { player: P0 });
    let s = act(&s, GameAction::KeepHand { player: P1 });
    assert_eq!(s.status, GameStatus::InProgress);
    assert_eq!(s.turn.number, 1);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.turn.step, Step::Upkeep);
    let herald = s.find_on_battlefield_named(P0, "Test Herald").unwrap();
    let o = s.object(herald).unwrap();
    assert_eq!((o.owner, o.controller), (P1, P0));
    assert!(!o.summoning_sick, "302.6: controlled since the turn began");
    assert_eq!(s.stack.len(), 1, "its enters trigger, waiting for priority");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}
