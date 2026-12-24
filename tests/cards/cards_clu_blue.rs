//! Behaviour tests for the blue cards whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

/// Senator Peacock: "Artifacts you control are Clues in addition to their
/// other types and have '{2}, Sacrifice this artifact: Draw a card.'
/// Whenever you sacrifice a Clue, target creature can't be blocked this
/// turn."
#[test]
fn senator_peacock_makes_artifacts_clues() {
    let s = Scenario::new()
        .battlefield(P0, &[SENATOR_PEACOCK, SOL_RING])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let peacock = bf(&s, P0, &SENATOR_PEACOCK);
    let ring = bf(&s, P0, &SOL_RING);
    assert!(s.characteristics(ring).unwrap().has_subtype("Clue"));
    assert_eq!(of_type(&s, P1, "Clue"), 0, "only yours");
    // It keeps its own mana ability.
    assert!(activate(&s, P0, ring, 0, vec![], Payment::default()).is_ok());
    let i = ability_index(&s, ring, "Draw a card");
    let s = activate(&s, P0, ring, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![obj(peacock)]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = attack(&to_declare_attackers(&s), P0, &[peacock], P1);
    let s = to_declare_blockers(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(bears, peacock)]).is_err());
}
