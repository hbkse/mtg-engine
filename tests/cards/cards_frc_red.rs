//! Behaviour tests for the red Reality Fracture Commander (FRC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Venser, Fervent Forger: "Flash"; "Copy target instant or sorcery spell an
/// opponent controls twice. You may choose new targets for the copies."
#[test]
fn venser_turns_a_spell_back_twice() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .mana(P1, ManaType::Red, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[VENSER_FERVENT_FORGER])
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENSER_FERVENT_FORGER,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = resolve_top(&choose_targets(
        &option(&s, P0, 0),
        P0,
        vec![Target::Object(bolt)],
    ));
    // One copy keeps its target, the other gets a new one.
    let mut targets = vec![P0, P1];
    while let Some(Decision::EffectChoice { .. }) = &s.pending {
        s = choose_targets(&s, P0, vec![Target::Player(targets.pop().unwrap())]);
    }
    assert!(targets.is_empty());
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (14, 17));
}

/// Venser, Fervent Forger: "Create two tokens that are copies of target
/// permanent an opponent controls. They gain haste. At the beginning of the
/// next end step, sacrifice them."
#[test]
fn venser_forges_two_hasty_copies_for_the_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VENSER_FERVENT_FORGER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENSER_FERVENT_FORGER,
        vec![],
        Payment::from_pool(),
    ));
    // Only the second mode has a target.
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let yours = bf(&s, P0, &GRIZZLY_BEARS);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(yours)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let copies = s.find_all_on_battlefield(P0, &HILL_GIANT);
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|c| s.has_keyword(*c, Keyword::Haste)));
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::End);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}
