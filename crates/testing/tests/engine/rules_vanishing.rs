//! Vanishing (rule 702.63).

use crate::common::*;
use mtg_engine::*;

fn time(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

fn vanisher(n: Option<u32>, instances: usize) -> CardDefinition {
    let mut c = CardDefinition::creature(
        OracleId::new("test-vanisher"),
        "Test Vanisher",
        "{0}",
        &["Spirit"],
        2,
        2,
    );
    for _ in 0..instances {
        c = c.vanishing(n);
    }
    c
}

/// Plays P0's upkeeps until turn `turn`'s upkeep triggers have resolved.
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

/// Rule 702.63a: "Vanishing 2": it enters with two time counters; each of
/// your upkeeps removes one; when the last is removed, it's sacrificed.
#[test]
fn rule_702_63a_vanishing_counts_down_and_sacrifices() {
    let s = Scenario::new()
        .card_in_hand(P0, vanisher(Some(2), 1))
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Test Vanisher").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Vanisher").unwrap();
    assert_eq!(time(&s, id), 2);
    let s = through_upkeep(&s, 3);
    assert_eq!(time(&s, id), 1);
    let s = through_upkeep(&s, 5);
    assert!(s.object(id).is_none(), "sacrificed as the last is removed");
    assert!(s.find_in_graveyard_named(P0, "Test Vanisher").is_some());
}

/// Rules 702.63b / 603.4: "Vanishing" without a number: with no time
/// counter it doesn't trigger (the intervening "if") and stays; time
/// counters put on it by another effect count down the same way.
#[test]
fn rule_702_63b_vanishing_without_a_number() {
    let s = Scenario::new()
        .permanent(P0, vanisher(None, 1))
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Vanisher").unwrap();
    assert_eq!(time(&s, id), 0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.stack.is_empty(), "no time counter: no trigger");
    let s = Scenario::new()
        .permanent(P0, vanisher(None, 1))
        .counters(P0, &OracleId::new("test-vanisher"), CounterKind::time(), 1)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Vanisher").unwrap();
    assert_eq!(time(&s, id), 1);
    let s = through_upkeep(&s, 3);
    assert!(s.object(id).is_none());
}

/// Rule 702.63c: two instances of vanishing each work separately: each
/// upkeep removes two time counters (each instance's trigger one).
#[test]
fn rule_702_63c_instances_work_separately() {
    let s = Scenario::new()
        .card_in_hand(P0, vanisher(Some(2), 2))
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Test Vanisher").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Vanisher").unwrap();
    assert_eq!(time(&s, id), 4, "each enters-with puts two");
    let s = through_upkeep(&s, 3);
    assert_eq!(time(&s, id), 2);
}

/// Rule 702.63b: "a permanent with vanishing" has the ability, with a number
/// or without, printed or granted; time counters alone, fading and
/// impending aren't it.
#[test]
fn rule_702_63_permanents_with_vanishing() {
    let plain =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &["Spirit"], 2, 2);
    let gives = Ability::vanishing(None).into_iter().fold(
        CardDefinition::enchantment(OracleId::new("giver"), "Giver", "{0}"),
        |c, ability| {
            c.with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::creature().named("Granted"),
                ability: Box::new(ability),
            }))
        },
    );
    let s = Scenario::new()
        .permanent(P0, plain("Three").vanishing(Some(3)))
        .counters(P0, &OracleId::new("Three"), CounterKind::time(), 3)
        .permanent(P0, plain("Numberless").vanishing(None))
        .permanent(P0, plain("Counters"))
        .counters(P0, &OracleId::new("Counters"), CounterKind::time(), 2)
        .permanent(P0, plain("Fader").fading(2))
        .permanent(P0, plain("Granted"))
        .permanent(P0, gives)
        .build();
    let with = s.objects_matching(
        &ObjectFilter::permanent().with_keyword_ability(KeywordAbility::Vanishing, true),
        P0,
        None,
    );
    let names: std::collections::BTreeSet<&str> = with
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.as_str())
        .collect();
    assert_eq!(
        names,
        ["Three", "Numberless", "Granted"].into_iter().collect()
    );
}
