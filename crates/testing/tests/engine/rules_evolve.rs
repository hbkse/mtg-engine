//! Evolve (rule 702.100): "Whenever a creature you control enters, if that
//! creature's power is greater than this creature's power and/or that
//! creature's toughness is greater than this creature's toughness, put a
//! +1/+1 counter on this creature"; "whenever this creature evolves"
//! (702.100d).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Mutant" 1/2 with evolve and "Whenever this creature evolves, you
/// gain 1 life."
fn mutant() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-mutant"),
        "Test Mutant",
        "{G}",
        &["Mutant"],
        1,
        2,
    )
    .with_ability(Ability::evolve())
    .with_ability(Ability::triggered(
        Trigger::evolves(),
        vec![],
        Effect::gain_life(1),
    ))
}

fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{G}",
        &["Beast"],
        power,
        toughness,
    )
}

/// Casts `entering` (a creature card) with the mutant on the battlefield
/// and resolves everything.
fn enter(entering: CardDefinition) -> GameState {
    let name = entering.name.clone();
    let s = Scenario::new()
        .permanent(P0, mutant())
        .card_in_hand(P0, entering)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, &name).unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState) -> u32 {
    let me = s.find_on_battlefield_named(P0, "Test Mutant").unwrap();
    s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Rules 702.100a / 702.100b: greater power, or greater toughness, is
/// enough; power is compared to power and toughness to toughness.
#[test]
fn rule_702_100a_evolve_on_greater_power_or_toughness() {
    let s = enter(creature("Strong", 2, 1));
    assert_eq!(counters(&s), 1, "greater power");
    let s = enter(creature("Tough", 0, 3));
    assert_eq!(counters(&s), 1, "greater toughness");
    // Rule 702.100d: it evolved.
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 702.100b: a creature whose power and toughness aren't greater
/// doesn't evolve it (a 2/1 against a 1/2 is greater only in power, and a
/// 1/2 in neither).
#[test]
fn rule_702_100b_evolve_needs_a_greater_stat() {
    let s = enter(creature("Same", 1, 2));
    assert_eq!(counters(&s), 0);
    assert_eq!(s.player(P0).life, 20, "it didn't evolve");
    let s = enter(creature("Small", 0, 1));
    assert_eq!(counters(&s), 0);
}

/// Rule 603.4: the condition is checked again on resolution: a 2/3 Test
/// Mutant (pumped in response) doesn't evolve from a 2/2.
#[test]
fn rule_603_4_evolve_rechecks_on_resolution() {
    let s = Scenario::new()
        .permanent(P0, mutant())
        .hand(P0, &[GRIZZLY_BEARS, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "evolve triggered");
    let me = s.find_on_battlefield_named(P0, "Test Mutant").unwrap();
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = cast_from(
        &s,
        P0,
        growth,
        vec![Target::Object(me)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(counters(&s), 0, "4/5 isn't smaller than 2/2");
}

/// Rule 702.100a: a creature that leaves before the trigger resolves is
/// judged as it last existed (608.2h).
#[test]
fn rule_702_100a_entering_creature_judged_as_it_last_existed() {
    let s = Scenario::new()
        .permanent(P0, mutant())
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-slay"), "Slay", "{G}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "evolve triggered");
    let on_bf = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let slay = s.find_in_hand_named(P0, "Slay").unwrap();
    let s = cast_from(
        &s,
        P0,
        slay,
        vec![Target::Object(on_bf)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    assert_eq!(counters(&s), 1);
}
