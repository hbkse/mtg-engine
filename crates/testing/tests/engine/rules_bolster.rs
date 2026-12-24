//! Bolster (rule 701.39): put N +1/+1 counters on a creature with the least
//! toughness among creatures you control, chosen as it resolves.

use crate::common::*;
use mtg_engine::*;

fn vanilla(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Soldier"],
        power,
        toughness,
    )
}

/// "Bolster N" as a sorcery for {0}.
fn bolster(n: i32) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-bolster"), "Test Bolster", "{0}")
        .spell(vec![], Effect::bolster(Amount::Fixed(n)))
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn cast_bolster(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Bolster").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Rule 701.39a: the counters go on the creature with the least toughness
/// (not the least power), with no choice when only one has it; an
/// opponent's smaller creature doesn't count.
#[test]
fn rule_701_39a_bolster_puts_counters_on_the_least_toughness() {
    let s = Scenario::new()
        .permanent(P0, vanilla("Wall", 0, 4))
        .permanent(P0, vanilla("Brute", 3, 2))
        .permanent(P1, vanilla("Mite", 1, 1))
        .card_in_hand(P0, bolster(2))
        .build();
    let s = cast_bolster(&s);
    assert!(s.pending.is_none(), "no tie, no choice");
    let brute = s.find_on_battlefield_named(P0, "Brute").unwrap();
    let wall = s.find_on_battlefield_named(P0, "Wall").unwrap();
    let mite = s.find_on_battlefield_named(P1, "Mite").unwrap();
    assert_eq!(plus_ones(&s, brute), 2);
    assert_eq!(plus_ones(&s, wall), 0);
    assert_eq!(plus_ones(&s, mite), 0);
}

/// Rule 701.39a: among creatures tied for the least toughness, the
/// bolstering player chooses one as it resolves; a tougher one can't be
/// chosen.
#[test]
fn rule_701_39a_bolster_chooses_among_the_tied() {
    let s = Scenario::new()
        .permanent(P0, vanilla("Left", 1, 2))
        .permanent(P0, vanilla("Right", 2, 2))
        .permanent(P0, vanilla("Big", 5, 5))
        .card_in_hand(P0, bolster(1))
        .build();
    let s = cast_bolster(&s);
    assert!(s.pending.is_some(), "two tied: a choice");
    let right = s.find_on_battlefield_named(P0, "Right").unwrap();
    let big = s.find_on_battlefield_named(P0, "Big").unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![big],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![right]);
    assert_eq!(plus_ones(&s, right), 1);
    let left = s.find_on_battlefield_named(P0, "Left").unwrap();
    assert_eq!(plus_ones(&s, left), 0);
}

/// Rule 701.39a: with no creature, bolster does nothing.
#[test]
fn rule_701_39a_bolster_with_no_creature_does_nothing() {
    let s = Scenario::new()
        .permanent(P1, vanilla("Mite", 1, 1))
        .card_in_hand(P0, bolster(3))
        .build();
    let s = cast_bolster(&s);
    assert!(s.pending.is_none());
    let mite = s.find_on_battlefield_named(P1, "Mite").unwrap();
    assert_eq!(plus_ones(&s, mite), 0);
}
