//! Behaviour tests for the red cards whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Whether the opponent may declare this block.
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    try_declare_blocks(&to_declare_blockers(s), P1, &[(blocker, attacker)]).is_ok()
}

/// Headliner Scarlett: "creatures target player controls can't block this
/// turn": also one that arrives later in the turn.
#[test]
fn headliner_scarlett_stops_a_players_blockers() {
    let s = Scenario::new()
        .hand(P0, &[HEADLINER_SCARLETT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_all(&s, &HEADLINER_SCARLETT, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = Scenario::new().battlefield(P1, &[AIR_ELEMENTAL]).add_to(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let scarlett = bf(&s, P0, &HEADLINER_SCARLETT);
    let s = attack(&to_declare_attackers(&s), P0, &[bears, scarlett], P1);
    for blocker in [HILL_GIANT, AIR_ELEMENTAL] {
        let blocker = bf(&s, P1, &blocker);
        assert!(!can_block(&s, blocker, bears));
    }
}

/// "At the beginning of your upkeep, exile the top card of your library face
/// down. You may look at and play that card this turn."
#[test]
fn headliner_scarlett_lets_you_play_the_top_card_this_turn() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HEADLINER_SCARLETT])
        .library(P0, &[MOUNTAIN, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s));
    let land = exiled(&s, &MOUNTAIN);
    assert!(s.object(land).unwrap().face_down);
    assert!(!s.view_for(P0).object(land).unwrap().card.unknown);
    assert!(s.view_for(P1).object(land).unwrap().card.unknown);
    // Not in the upkeep: a land is played in a main phase.
    let play = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(play(&s).is_err());
    let main = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let played = play(&main).unwrap();
    assert!(!played.object(bf(&played, P0, &MOUNTAIN)).unwrap().face_down);
    // Not after the turn.
    let later = advance_until(&main, |s| {
        s.turn.active_player == P0 && s.turn.number > main.turn.number && {
            s.turn.step == Step::PrecombatMain
        }
    });
    assert!(play(&later).is_err());
}
