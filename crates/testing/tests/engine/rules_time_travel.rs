//! Time travel (rule 701.56).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn time(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

/// "Time travel." for {U}.
fn travel_spell() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-time-travel"), "Test Travel", "{U}")
        .spell(vec![], Effect::time_travel())
}

/// A 3/3 with "Suspend 2—{G}".
fn suspended_beast() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-time-travel-beast"),
        "Suspended Beast",
        "{4}{G}",
        &["Beast"],
        3,
        3,
    )
    .suspend(2, "{G}")
}

/// P0 has a Grizzly Bears with two time counters, a Forest with none and a
/// suspended Beast with two; P1's Hill Giant has one. P0's hand has two
/// "Time travel" spells.
fn position() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::time(), 2)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::time(), 1)
        .card_in_hand(P0, suspended_beast())
        .card_in_hand(P0, travel_spell())
        .card_in_hand(P0, travel_spell())
        .mana(P0, ManaType::Green, 1)
        .build();
    let beast = s.player(P0).hand[0];
    let suspend = GameAction::suspend(P0, beast).payment(Payment::from_pool());
    let mut s = act(&s, suspend.build());
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 2);
    let (bears, beast) = (bf(&s, P0, &GRIZZLY_BEARS), s.exile[0]);
    (s, bears, beast)
}

/// Casts the first "Time travel" in P0's hand and resolves it.
fn travel(s: &GameState) -> GameState {
    let spell = s.player(P0).hand[0];
    resolve_stack(&cast_from(s, P0, spell, vec![], Payment::from_pool()).unwrap())
}

fn asked(s: &GameState) -> String {
    queries::pending_description(s).expect("a decision").text
}

/// Rule 701.56a: the choice is among permanents you control with a time
/// counter and suspended cards you own; each chosen one gets or loses one.
#[test]
fn rule_701_56a_a_counter_is_put_on_one_and_removed_from_another() {
    let (s, bears, beast) = position();
    let s = travel(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let mut among = candidates.clone();
    among.sort();
    let mut expected = vec![bears, beast];
    expected.sort();
    assert_eq!(among, expected);
    assert_eq!(
        asked(&s),
        "Choose any number of permanents you control with time counters on them and/or cards you own in exile with time counters on them to put a time counter on"
    );
    let s = choose(&s, P0, vec![bears]);
    // Only the others may lose one, and nothing changes before both choices
    // are made.
    assert_eq!(
        asked(&s),
        "Choose any number of permanents you control with time counters on them and/or cards you own in exile with time counters on them to remove a time counter from"
    );
    let again = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, again, &ApplyFlags::NONE).is_err());
    assert_eq!(time(&s, bears), 2);
    let s = choose(&s, P0, vec![beast]);
    assert!(s.pending.is_none());
    assert_eq!((time(&s, bears), time(&s, beast)), (3, 1));
    assert_eq!(time(&s, bf(&s, P1, &HILL_GIANT)), 1);
}

/// Rule 701.56a: any number may be chosen, none included.
#[test]
fn rule_701_56a_nothing_need_be_chosen() {
    let (s, bears, beast) = position();
    let s = choose(&choose(&travel(&s), P0, vec![]), P0, vec![]);
    assert!(s.pending.is_none());
    assert_eq!((time(&s, bears), time(&s, beast)), (2, 2));
}

/// Rules 701.56a / 702.62a: removing the last time counter from a suspended
/// card triggers its last ability.
#[test]
fn rule_701_56a_the_last_counter_of_a_suspended_card() {
    let (s, _, beast) = position();
    let s = choose(&choose(&travel(&s), P0, vec![]), P0, vec![beast]);
    assert!(s.stack.is_empty());
    let s = choose(&choose(&travel(&s), P0, vec![]), P0, vec![beast]);
    assert_eq!(time(&s, beast), 0);
    assert_eq!(s.stack.len(), 1, "it may be cast");
}
