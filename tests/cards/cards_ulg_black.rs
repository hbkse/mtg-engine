//! Urza's Legacy (ULG): black cards.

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

/// The damage is the creature's controller's, not the Aura's controller's.
#[test]
fn treacherous_link_hurts_the_creatures_controller() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &TREACHEROUS_LINK, P1, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = on(&s, P1, &BEAR_CUB);
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    on(&s, P1, &BEAR_CUB);
}

/// Only with an empty hand; the opponent loses the whole hand.
#[test]
fn brink_of_madness_empties_the_other_hand() {
    let s = |hand: &[OracleId]| {
        Scenario::new()
            .step(Step::Draw)
            .active_player(P1)
            .battlefield(P0, &[BRINK_OF_MADNESS])
            .hand(P0, hand)
            .hand(P1, &[FOREST, BEAR_CUB])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let empty = to_upkeep_trigger(&s(&[]));
    let empty = resolve_stack(&choose_targets(&empty, P0, vec![Target::Player(P1)]));
    assert_eq!(empty.player(P1).hand.len(), 0);
    assert!(empty.find_in_graveyard(P0, &BRINK_OF_MADNESS).is_some());
    let one = advance_until(&s(&[FOREST]), |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    on(&one, P0, &BRINK_OF_MADNESS);
}

/// A creature going to the opponent's graveyard wakes it, one going to its
/// controller's doesn't.
#[test]
fn lurking_skirge_watches_the_opponents_graveyard() {
    for (owner, wakes) in [(P1, true), (P0, false)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[LURKING_SKIRGE])
            .battlefield(owner, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let bear = on(&s, owner, &BEAR_CUB);
        let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
        assert_eq!(s.is_creature(on(&s, P0, &LURKING_SKIRGE)), wakes);
    }
}

/// The opponent loses 1, and its controller gains what was lost.
#[test]
fn subversion_drains_one() {
    let s = Scenario::new()
        .step(Step::Draw)
        .active_player(P1)
        .battlefield(P0, &[SUBVERSION])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}
