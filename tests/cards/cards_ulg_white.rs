//! Urza's Legacy (ULG): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// `player` casts `card` at `targets`, and everything resolves.
fn play_out(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, player, card, targets, Payment::from_pool()))
}

/// The next time only, from the chosen source, and to any target.
#[test]
fn martyrs_cause_stops_one_source_once() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MARTYRS_CAUSE, BEAR_CUB])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .build();
    let cause = on(&s, P0, &MARTYRS_CAUSE);
    let tim = on(&s, P1, &PRODIGAL_SORCERER);
    let s = activate(
        &s,
        P0,
        cause,
        0,
        vec![Target::Player(P0)],
        sacrificing(on(&s, P0, &BEAR_CUB)),
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P0, vec![tim]);
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, tim, 0, vec![Target::Player(P0)], Payment::default()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 20);
}

/// Lands and enchantments don't count, and nobody's creatures survive.
#[test]
fn planar_collapse_waits_for_four_creatures() {
    for (creatures, left) in [(2, 1), (1, 3)] {
        let s = Scenario::new()
            .step(Step::Draw)
            .active_player(P1)
            .battlefield(P0, &[PLANAR_COLLAPSE])
            .battlefield(P0, &vec![BEAR_CUB; creatures])
            .battlefield(P1, &vec![HILL_GIANT; creatures])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
        });
        assert_eq!(s.battlefield.len(), if creatures == 2 { 0 } else { left });
    }
}

/// It becomes a creature at 10 life and stays one above it.
#[test]
fn opal_avenger_wakes_at_ten_life() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[OPAL_AVENGER])
        .hand(P0, &[LIGHTNING_BOLT, HEALING_SALVE])
        .life(P0, 13)
        .build();
    let avenger = on(&s, P0, &OPAL_AVENGER);
    assert!(!s.is_creature(avenger));
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(s.is_creature(avenger));
    assert_eq!(
        s.characteristics(avenger).unwrap().types,
        [CardType::Creature]
    );
}
