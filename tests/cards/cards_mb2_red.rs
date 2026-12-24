//! Mystery Booster 2 (MB2): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Maddening Hex

/// The opponent's noncreature spell costs them the roll; with no other
/// opponent the Aura stays (its ruling).
#[test]
fn maddening_hex_punishes_noncreature_spells() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[MADDENING_HEX, SOL_RING])
        .hand(P1, &[SHOCK])
        .build();
    let s = cast(
        &s,
        P0,
        &MADDENING_HEX,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let hex = bf(&s, P0, &MADDENING_HEX);
    let own = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(own.stack.len(), 1, "not the enchanted player's");
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let rolled = s.history.this_turn.iter().find_map(|e| match e {
        GameEvent::DieRolled { player, result, .. } => Some((*player, *result)),
        _ => None,
    });
    let (player, result) = rolled.expect("a roll");
    assert_eq!(player, P0);
    assert_eq!(s.player(P1).life, 20 - result);
    assert_eq!(s.object(hex).unwrap().attached_to_player, Some(P1));
}

/// On yourself, the Aura moves on to your opponent after hurting you.
#[test]
fn maddening_hex_moves_to_another_of_your_opponents() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MADDENING_HEX, GRIZZLY_BEARS, SOL_RING])
        .build();
    let s = cast(
        &s,
        P0,
        &MADDENING_HEX,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let hex = bf(&s, P0, &MADDENING_HEX);
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert!(s.player(P0).life < 20);
    assert_eq!(s.object(hex).unwrap().attached_to_player, Some(P1));
}
