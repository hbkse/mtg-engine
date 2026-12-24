//! Behaviour tests for the blue Zendikar Rising Commander (ZNC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn prowled() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// `attacker` connects, then the postcombat main phase with {3}{U}.
fn after_combat(attacker: OracleId) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[attacker.clone(), FOREST])
        .battlefield(P1, &[HILL_GIANT, ISLAND, SOL_RING])
        .hand(P0, &[ENIGMA_THIEF])
        .build();
    let a = bf(&s, P0, &attacker);
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    s.players[0].mana_pool.add(ManaType::Blue, 4);
    s
}

/// Enigma Thief for its prowl cost once a Rogue connected; as it enters, one
/// nonland permanent of the opponent's returns.
#[test]
fn enigma_thief_prowls_after_a_rogue_connected() {
    let s = after_combat(GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &ENIGMA_THIEF, vec![], prowled()).is_err());

    let s = after_combat(INVISIBLE_STALKER);
    let s = resolve_top(&cast(&s, P0, &ENIGMA_THIEF, vec![], prowled()));
    let thief = bf(&s, P0, &ENIGMA_THIEF);
    assert_eq!(pt(&s, thief), (5, 5));
    assert!(s.has_keyword(thief, Keyword::Flying));
    let refused = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(bf(&s, P1, &ISLAND)), "a land");
    assert!(refused(thief), "your own");
    let ring = bf(&s, P1, &SOL_RING);
    let bounced = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(bounced.find_in_hand(P1, &SOL_RING).is_some());
    assert!(bounced.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // "Up to one".
    let kept = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(kept.player(P1).hand.is_empty());
}
