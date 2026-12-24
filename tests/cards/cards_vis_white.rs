//! Behaviour tests for the white Visions (VIS) cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Equipoise: for lands, then artifacts, then creatures, the excess over
/// your own phases out, chosen by you; an artifact creature gone in the
/// second pass isn't counted in the third.
#[test]
fn equipoise_phases_out_the_excess() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[EQUIPOISE, PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST, FOREST, ORNITHOPTER, HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forests: Vec<ObjectId> = s.permanents_controlled_by(P1)[..3].to_vec();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = choose(&s, P0, vec![forests[0], forests[2]]);
    let gone = |id| s.object(id).unwrap().phased_out.is_some();
    assert!(gone(forests[0]) && !gone(forests[1]) && gone(forests[2]));
    assert!(gone(thopter));
    assert!(
        !gone(giant),
        "one creature each once the Ornithopter is gone"
    );
    assert!(s.pending.is_none());
}

/// Eye of Singularity: duplicates are destroyed as it enters, basic lands
/// excepted; later a permanent destroys the others with its name.
#[test]
fn eye_of_singularity_leaves_one_of_each_name() {
    let s = pool_for(Scenario::new(), P0, "{3}{W}{1}{G}")
        .hand(P0, &[EYE_OF_SINGULARITY, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, ORNITHOPTER])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &EYE_OF_SINGULARITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 4);
    assert_eq!(s.permanents_controlled_by(P1).len(), 3);
    let s = resolve_stack(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Peace Talks: this turn and the next, no creature attacks, and no spell or
/// activated ability targets a player or permanent; then it's over.
#[test]
fn peace_talks_lasts_two_turns() {
    let s = pool_for(Scenario::new(), P0, "{1}{W}")
        .hand(P0, &[PEACE_TALKS, SHOCK])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &PEACE_TALKS, vec![], Payment::from_pool()));
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let shock = |s: &GameState, t| try_cast(s, P0, &SHOCK, vec![t], Payment::tap(&[land]));
    assert!(shock(&s, Target::Player(P1)).is_err());
    assert!(shock(&s, Target::Object(giant)).is_err());
    let theirs = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let theirs = act(&theirs, GameAction::pass(P1));
    assert!(shock(&theirs, Target::Player(P1)).is_err());
    let after = advance_until(&s, |s| {
        s.turn.number > 2
            || matches!(&s.pending, Some(Decision::DeclareAttackers { .. }))
                && s.turn.active_player == P1
                && try_declare_attack(s, P1, &[giant], P0).is_ok()
    });
    assert_eq!(after.turn.number, 3, "the Giant could never attack");
    let after = advance_until(&after, |s| s.turn.step == Step::PrecombatMain);
    assert!(shock(&after, Target::Player(P1)).is_ok());
    assert!(shock(&after, Target::Object(giant)).is_ok());
}

/// Tithe: one Plains, or two if the opponent controls more lands.
#[test]
fn tithe_finds_two_when_behind() {
    let go = |theirs: &[OracleId]| {
        let s = pool_for(Scenario::new(), P0, "{W}")
            .hand(P0, &[TITHE])
            .battlefield(P0, &[PLAINS])
            .battlefield(P1, theirs)
            .library(P0, &[PLAINS, FOREST, PLAINS, PLAINS])
            .build();
        let plains: Vec<ObjectId> = s
            .player(P0)
            .library
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == "Plains")
            .collect();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TITHE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        [1, 2].map(|n| {
            let action = GameAction::ChooseObjects {
                player: P0,
                objects: plains[..n].to_vec(),
            };
            apply(&s, action, &ApplyFlags::NONE)
                .ok()
                .map(|s| s.player(P0).hand.len())
        })
    };
    assert_eq!(go(&[FOREST]), [Some(1), None]);
    assert_eq!(go(&[FOREST, FOREST]), [Some(1), Some(2)]);
}
