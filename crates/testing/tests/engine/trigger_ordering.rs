//! Simultaneous triggered abilities (rules 101.4, 603.3b): the engine puts
//! them on the stack in APNAP order without asking anyone, each player's in
//! the order they triggered, and marks each player's group with a shared
//! `trigger_batch` that a client may offer to reorder. The marker lives only
//! in the state returned by the `apply` call that put the group on the stack.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::stack::{StackEntry, StackSource};
use mtg_engine::*;

fn source_name(entry: &StackEntry) -> String {
    match &entry.source {
        StackSource::Ability { source_name, .. } => source_name.clone(),
        StackSource::Spell(_) => "spell".into(),
    }
}

/// P0 casts Bear Cub with two "another creature you control enters"
/// permanents out; P1 has two Authority of the Consuls. Returns the state
/// just before the last pass that resolves the Bear Cub.
fn bear_cub_on_the_stack(p1_authorities: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FOREST, FOREST, SKYKNIGHT_SQUIRE, HINTERLAND_SANCTIFIER],
        )
        .battlefield(P1, &vec![AUTHORITY_OF_THE_CONSULS; p1_authorities])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap()
}

#[test]
fn simultaneous_triggers_go_on_the_stack_in_apnap_order_with_a_batch_per_player() {
    let s = bear_cub_on_the_stack(2);
    // P1 passes: the Bear Cub resolves and four abilities trigger at once.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();

    assert_eq!(s.pending, None, "nobody is asked to order them");
    let names: Vec<String> = s.stack.iter().map(source_name).collect();
    assert_eq!(
        names,
        [
            "Skyknight Squire",
            "Hinterland Sanctifier",
            "Authority of the Consuls",
            "Authority of the Consuls",
        ],
        "the active player's triggers go on the stack first (bottom), in the order \
         their sources entered the battlefield"
    );
    let controllers: Vec<PlayerId> = s.stack.iter().map(|e| e.controller).collect();
    assert_eq!(controllers, [P0, P0, P1, P1]);

    let batches: Vec<Option<u32>> = s.stack.iter().map(|e| e.trigger_batch).collect();
    assert!(batches.iter().all(Option::is_some), "{batches:?}");
    assert_eq!(batches[0], batches[1], "P0's two triggers share a batch");
    assert_eq!(batches[2], batches[3], "P1's two triggers share a batch");
    assert_ne!(batches[0], batches[2], "one batch per player");
    assert_eq!(s.priority, Some(P0));
}

#[test]
fn batch_markers_are_cleared_by_the_next_action() {
    let s = bear_cub_on_the_stack(2);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(s.stack.iter().all(|e| e.trigger_batch.is_some()));

    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 4, "nothing resolved yet");
    assert!(
        s.stack.iter().all(|e| e.trigger_batch.is_none()),
        "the triggers can no longer be reordered"
    );
}

#[test]
fn a_lone_trigger_has_no_batch_marker() {
    let s = bear_cub_on_the_stack(1);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 3);
    let top = s.stack.last().unwrap();
    assert_eq!(top.controller, P1);
    assert_eq!(
        top.trigger_batch, None,
        "P1 put only one trigger on the stack"
    );
    assert!(s.stack[0].trigger_batch.is_some());
    assert_eq!(s.stack[0].trigger_batch, s.stack[1].trigger_batch);
}

#[test]
fn a_batch_waiting_on_a_target_choice_keeps_its_marker_until_complete() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, SKYKNIGHT_SQUIRE, HINTERLAND_SANCTIFIER],
        )
        .hand(P0, &[VIASHINO_PYROMANCER])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &VIASHINO_PYROMANCER,
        vec![],
        Payment::tap(&mountains),
    );
    let s = resolve_top(&s);
    // The two untargeted triggers are on the stack; the Pyromancer's own
    // enters trigger (it entered last) waits for its target.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert_eq!(s.stack.len(), 2);
    let batch = s.stack[0].trigger_batch;
    assert!(batch.is_some());
    assert_eq!(s.stack[1].trigger_batch, batch);

    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 3);
    assert!(
        s.stack.iter().all(|e| e.trigger_batch == batch),
        "the whole group shares the batch once it is on the stack"
    );
    assert_eq!(source_name(&s.stack[2]), "Viashino Pyromancer");

    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.stack.iter().all(|e| e.trigger_batch.is_none()));
}

#[test]
fn batch_markers_round_trip_through_json() {
    let s = bear_cub_on_the_stack(2);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert!(json.contains("\"trigger_batch\""));
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
}
