//! How a puzzle's opponent blocks (`mtg_engine_opponent`).

use crate::common::*;
use mtg_engine::*;
use mtg_engine_opponent::blocking::{opponent_blocks, sensible_assignment};

fn body(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Soldier"],
        power,
        toughness,
    )
}

fn bander(name: &str, power: i32, toughness: i32) -> CardDefinition {
    body(name, power, toughness).with_keywords(&[Keyword::Banding])
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// Rule 702.22j: the opponent divides the damage of an attacker their
/// creature with banding blocks, and lets as little of theirs die as they
/// can: all of it to one that survives, or else to the one with the least
/// power.
#[test]
fn the_opponent_spares_what_it_can() {
    let after = |power: i32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, body("Big", power, 9))
            .permanent(P1, bander("A", 2, 2))
            .permanent(P1, body("C", 1, 3))
            .permanent(P1, body("D", 1, 6))
            .build();
        let big = named(&s, P0, "Big");
        let blockers = ["A", "C", "D"].map(|n| (named(&s, P1, n), big));
        let s = to_declare_blockers(&attack(&s, P0, &[big], P1));
        let s = try_declare_blocks(&s, P1, &blockers).unwrap();
        let s = advance_until(&s, |s| s.pending.is_some());
        let chosen = sensible_assignment(&s, s.pending.as_ref().unwrap());
        assert_eq!(chosen.len(), 1);
        let answer = GameAction::AssignCombatDamage {
            player: P1,
            assignment: chosen,
        };
        let s = apply(&s, answer, &ApplyFlags::auto_pass(&[P1])).unwrap();
        ["A", "C", "D"].map(|n| s.find_on_battlefield_named(P1, n).is_some())
    };
    assert_eq!(after(5), [true, true, true], "D survives 5");
    assert_eq!(after(6), [true, false, true], "C has the least power");
}

/// Rule 509.1b: only blocks that could be made count toward the most the
/// opponent compares, so the one creature that can block the attacker does,
/// however many beside it can't.
#[test]
fn the_opponent_blocks_with_the_only_creature_that_can() {
    let s = (0..14)
        .fold(Scenario::new(), |s, _| {
            s.permanent(P1, body("walker", 1, 1))
        })
        .permanent(P1, body("archer", 1, 3).with_keywords(&[Keyword::Reach]))
        .permanent(P0, body("flyer", 2, 1).with_keywords(&[Keyword::Flying]))
        .step(Step::DeclareAttackers)
        .build();
    assert_eq!(opponent_blocks(&s), None, "nothing asks for blocks");
    let (flyer, archer) = (named(&s, P0, "flyer"), named(&s, P1, "archer"));
    let s = attack(&s, P0, &[flyer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = BlockDeclaration {
        blocker: archer,
        attacker: flyer,
    };
    assert_eq!(opponent_blocks(&s), Some(vec![block]));
}
