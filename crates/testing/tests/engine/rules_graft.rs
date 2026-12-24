//! Graft (keyword ability 702.58): "This permanent enters with N +1/+1
//! counters on it" and "Whenever another creature enters, if this permanent
//! has a +1/+1 counter on it, you may move a +1/+1 counter from this
//! permanent onto that creature."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn grafter(n: i32, instances: usize) -> CardDefinition {
    (0..instances).fold(
        CardDefinition::creature(
            OracleId::new("test-grafter"),
            "Grafter",
            "{0}",
            &["Mutant"],
            0,
            0,
        ),
        |c, _| c.graft(n),
    )
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn cast_named(s: &GameState, name: &str) -> GameState {
    let id = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, id, vec![], Payment::default()).unwrap())
}

/// Rule 702.58a: it enters with N counters; another creature entering may
/// take one (any creature, an opponent's too).
#[test]
fn rule_702_58a_graft_enters_with_counters_and_moves_one() {
    let bear = CardDefinition::creature(OracleId::new("test-bear"), "Bear", "{0}", &["Bear"], 2, 2);
    let s = Scenario::new()
        .card_in_hand(P0, grafter(2, 1))
        .card_in_hand(P0, bear)
        .build();
    let s = cast_named(&s, "Grafter");
    let grafter = s.find_on_battlefield_named(P0, "Grafter").unwrap();
    assert_eq!(counters(&s, grafter), 2);
    let s = cast_named(&s, "Bear");
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_prompt_readable("graft", &s);
    let s = option(&s, P0, 1);
    let bear = s.find_on_battlefield_named(P0, "Bear").unwrap();
    assert_eq!(counters(&s, grafter), 1);
    assert_eq!(counters(&s, bear), 1);
}

/// Rule 702.58a: "you may": declining moves nothing; with no counter left
/// it doesn't trigger (an intervening "if", 603.4).
#[test]
fn rule_702_58a_graft_is_optional_and_needs_a_counter() {
    let s = Scenario::new()
        .permanent(P0, grafter(1, 1))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let grafter = s.find_on_battlefield_named(P0, "Grafter").unwrap();
    // A Scenario permanent enters with no counters.
    assert_eq!(counters(&s, grafter), 0);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Rule 702.58b: each instance works separately.
#[test]
fn rule_702_58b_each_graft_works_separately() {
    let bear = CardDefinition::creature(OracleId::new("test-bear"), "Bear", "{0}", &["Bear"], 2, 2);
    let s = Scenario::new()
        .card_in_hand(P0, grafter(1, 2))
        .card_in_hand(P0, bear)
        .build();
    let s = cast_named(&s, "Grafter");
    let grafter = s.find_on_battlefield_named(P0, "Grafter").unwrap();
    assert_eq!(counters(&s, grafter), 2);
    let s = cast_named(&s, "Bear");
    assert_eq!(s.stack.len(), 2);
}
