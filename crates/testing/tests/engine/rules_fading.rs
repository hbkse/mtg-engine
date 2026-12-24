//! Fading (rule 702.32).

use crate::common::*;
use mtg_engine::*;

const FADER: &str = "Test Fader";

fn fade(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::fade())
}

fn fader(n: u32, instances: usize) -> CardDefinition {
    let c = CardDefinition::creature(OracleId::new("test-fader"), FADER, "{0}", &["Spirit"], 2, 2);
    (0..instances).fold(c, |c, _| c.fading(n))
}

/// The fader cast and resolved on P0's first turn.
fn entered(n: u32, instances: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .card_in_hand(P0, fader(n, instances))
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, FADER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, FADER).unwrap();
    (s, id)
}

/// Turn `turn`'s upkeep, its triggers resolved.
fn through_upkeep(s: &GameState, turn: u32) -> GameState {
    let mut s = advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep);
    for _ in 0..10 {
        if s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Rule 702.32a: "Fading 2": it enters with two fade counters, each of its
/// controller's upkeeps removes one, and it's sacrificed not as the last is
/// removed but in the next upkeep, when none can be.
#[test]
fn rule_702_32a_fading_sacrifices_when_no_counter_can_be_removed() {
    let (s, id) = entered(2, 1);
    assert_eq!(fade(&s, id), 2);
    let s = through_upkeep(&s, 2);
    assert_eq!(fade(&s, id), 2, "only its controller's upkeep");
    let s = through_upkeep(&s, 3);
    assert_eq!(fade(&s, id), 1);
    let s = through_upkeep(&s, 5);
    assert_eq!(fade(&s, id), 0, "the last counter is gone, it stays");
    let s = through_upkeep(&s, 7);
    assert!(s.object(id).is_none(), "nothing to remove: sacrificed");
    assert!(s.find_in_graveyard_named(P0, FADER).is_some());
}

/// Rules 702.32a / 113.2c: two instances of fading function independently:
/// each puts its counters on it and each upkeep trigger removes one.
#[test]
fn rule_702_32a_instances_work_separately() {
    let (s, id) = entered(1, 2);
    assert_eq!(fade(&s, id), 2);
    let s = through_upkeep(&s, 3);
    assert_eq!(fade(&s, id), 0, "each trigger removed one");
    let s = through_upkeep(&s, 5);
    assert!(s.object(id).is_none());
}

/// Rule 603.4: fading's trigger has no intervening "if", unlike
/// vanishing's (702.63a): without fade counters (put onto the battlefield
/// by nothing that gave it any) it still triggers and sacrifices.
#[test]
fn rule_702_32a_no_counters_still_triggers() {
    let s = Scenario::new()
        .permanent(P0, fader(3, 1))
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield_named(P0, FADER).unwrap();
    assert_eq!(fade(&s, id), 0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(id).is_none());
}

/// Rule 702.1: "a permanent with fading" is one that has the ability,
/// printed or granted, whatever its N or its counters; a permanent with fade
/// counters alone, or with vanishing, doesn't have it.
#[test]
fn rule_702_32a_permanents_with_fading() {
    let plain =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &["Spirit"], 2, 2);
    let gives = CardDefinition::enchantment(OracleId::new("giver"), "Giver", "{0}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().named("Granted"),
            ability: Box::new(Ability::fading(1).remove(1)),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, fader(5, 1))
        .permanent(P0, plain("Counters"))
        .counters(P0, &OracleId::new("Counters"), CounterKind::fade(), 2)
        .permanent(P0, plain("Vanisher").vanishing(Some(3)))
        .permanent(P0, plain("Granted"))
        .permanent(P0, gives)
        .build();
    let with_fading = s.objects_matching(
        &ObjectFilter::permanent().with_keyword_ability(KeywordAbility::Fading, true),
        P0,
        None,
    );
    let names: std::collections::BTreeSet<&str> = with_fading
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.as_str())
        .collect();
    assert_eq!(names, [FADER, "Granted"].into_iter().collect());
}

/// Rules 604.3 / 122.1: "[this creature]'s power and toughness are each
/// equal to the number of fade counters on it": it shrinks as they're
/// removed.
#[test]
fn rule_604_3_a_size_counted_in_its_own_fade_counters() {
    let golem = fader(3, 1)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::fade_counters(),
                toughness: Amount::fade_counters(),
            },
        ));
    let s = Scenario::new()
        .card_in_hand(P0, golem)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, FADER).unwrap();
    assert_eq!(s.power(card), Some(0), "none on a card in hand");
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, FADER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    let s = through_upkeep(&s, 3);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}
