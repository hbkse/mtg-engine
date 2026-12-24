//! Behaviour tests for the red Transformers (BOT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Slicer, Hired Muscle: in the opponent's upkeep, lent to them untapped,
/// goaded and not to be sacrificed, or else it converts.
#[test]
fn slicer_fights_for_whoever_is_attacking() {
    let slicer = SLICER_HIRED_MUSCLE_SLICER_HIGH_SPEED_ANTAGONIST;
    let s = at_upkeep_of(
        Scenario::new().battlefield_tapped(P0, std::slice::from_ref(&slicer)),
        P1,
    );
    let id = bf(&s, P0, &slicer);
    let asked = resolve_top(&s);
    let kept = option(&asked, P0, 0);
    assert_eq!(kept.object(id).unwrap().controller, P0);
    assert_eq!(face_name(&kept, id), "Slicer, High-Speed Antagonist");

    let lent = option(&asked, P0, 1);
    let o = lent.object(id).unwrap();
    assert_eq!((o.controller, o.tapped), (P1, false));
    assert_eq!(face_name(&lent, id), "Slicer, Hired Muscle");
    let s = to_declare_attackers(&lent);
    // Goaded by P0, with nobody else to attack: it attacks P0 (701.38b).
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[id], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 14, "double strike");
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
    assert_eq!(s.object(id).unwrap().controller, P0);
}

/// Slicer, High-Speed Antagonist: converts at end of combat after a hit.
#[test]
fn slicer_converts_at_end_of_combat() {
    let slicer = SLICER_HIRED_MUSCLE_SLICER_HIGH_SPEED_ANTAGONIST;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&slicer))
        .build();
    let id = bf(&s, P0, &slicer);
    let s = resolve_stack(&hit_unblocked(&s, id));
    assert_eq!(face_name(&s, id), "Slicer, High-Speed Antagonist");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(face_name(&resolve_stack(&s), id), "Slicer, Hired Muscle");
}
