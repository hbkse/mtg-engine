//! Mentor (rule 702.134): "Whenever this creature attacks, put a +1/+1
//! counter on target attacking creature with power less than this
//! creature's power."

use crate::common::*;
use mtg_engine::*;

/// A vanilla creature of the given size, with `mentors` instances of
/// mentor.
fn creature(name: &str, power: i32, toughness: i32, mentors: usize) -> CardDefinition {
    let mut def = CardDefinition::creature(
        OracleId::new(format!("test-{}", name.to_lowercase().replace(" ", "-"))),
        name,
        "{0}",
        &["Soldier"],
        power,
        toughness,
    );
    for _ in 0..mentors {
        def = def.with_ability(Ability::mentor());
    }
    def
}

/// P0 controls each creature, declares them all as attackers; the state
/// with the mentor triggers waiting for their targets.
fn attack_with(defs: Vec<CardDefinition>) -> (GameState, Vec<ObjectId>) {
    attack_with_answer(defs, None)
}

/// `attack_with`, with a card in P1's hand.
fn attack_with_answer(
    defs: Vec<CardDefinition>,
    answer: Option<CardDefinition>,
) -> (GameState, Vec<ObjectId>) {
    let mut sc = Scenario::new();
    if let Some(card) = answer {
        sc = sc.card_in_hand(P1, card);
    }
    let names: Vec<String> = defs.iter().map(|d| d.name.clone()).collect();
    for d in defs {
        sc = sc.permanent(P0, d);
    }
    let s = sc.build();
    let ids: Vec<ObjectId> = names
        .iter()
        .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (attack(&s, P0, &ids, P1), ids)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Rule 702.134a: the target is an attacking creature with power less than
/// the mentor's: not one with equal power, not the mentor itself.
#[test]
fn rule_702_134a_mentor_targets_an_attacker_with_lesser_power() {
    let (s, ids) = attack_with(vec![
        creature("Test Mentor", 3, 3, 1),
        creature("Test Pupil", 2, 2, 0),
        creature("Test Peer", 3, 3, 0),
    ]);
    let (mentor, pupil, peer) = (ids[0], ids[1], ids[2]);
    for wrong in [mentor, peer] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "power 3 isn't less than 3"
        );
    }
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(pupil)]));
    assert_eq!(plus_ones(&s, pupil), 1);
    assert_eq!(s.power(pupil), Some(3));
}

/// Rule 702.134a: a creature that isn't attacking can't be the target.
#[test]
fn rule_702_134a_mentor_needs_an_attacking_target() {
    let s = Scenario::new()
        .permanent(P0, creature("Test Mentor", 3, 3, 1))
        .permanent(P0, creature("Test Pupil", 1, 1, 0))
        .build();
    let mentor = s.find_on_battlefield_named(P0, "Test Mentor").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mentor], P1);
    // No legal target: the trigger is removed (603.3d).
    assert!(
        s.stack.is_empty(),
        "no attacking creature with lesser power"
    );
    assert!(!matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}

/// Rules 702.134b / 608.2b (Boros Challenger's rulings): each instance
/// triggers; both target the same 2/2, the first makes it 3/3 and the
/// second, whose target no longer has lesser power, does nothing.
#[test]
fn rule_702_134b_each_mentor_triggers_and_power_is_checked_on_resolution() {
    let (s, ids) = attack_with(vec![
        creature("Test Mentor", 3, 3, 2),
        creature("Test Pupil", 2, 2, 0),
    ]);
    let pupil = ids[1];
    let mut s = s;
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Object(pupil)]);
    }
    assert_eq!(s.stack.len(), 2, "two mentor triggers");
    let s = resolve_all(&s);
    assert_eq!(
        plus_ones(&s, pupil),
        1,
        "the second's target became illegal"
    );
}

/// Rules 702.134a / 113.7a (Boros Challenger's ruling): if the mentor left
/// the battlefield, its power as it last existed is compared.
#[test]
fn rule_702_134a_mentor_that_left_uses_its_last_known_power() {
    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Destroy(Objects::Target(0)),
    );
    let (s, ids) = attack_with_answer(
        vec![
            creature("Test Mentor", 3, 3, 1),
            creature("Test Pupil", 2, 2, 0),
        ],
        Some(doom),
    );
    let (mentor, pupil) = (ids[0], ids[1]);
    let s = choose_targets(&s, P0, vec![Target::Object(pupil)]);
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, "Test Doom").unwrap();
    let s = cast_from(
        &s,
        P1,
        card,
        vec![Target::Object(mentor)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Test Mentor").is_none());
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, pupil), 1);
}

/// "Equipped creature has mentor. Whenever equipped creature mentors a
/// creature, put a shield counter on that creature. Equip {0}"
fn aegis() -> CardDefinition {
    CardDefinition::equipment(OracleId::new("test-aegis"), "Test Aegis", "{0}", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::mentor()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::mentors(ObjectFilter::attached()),
                vec![],
                Effect::PutCounters {
                    on: Objects::TriggeringOther,
                    counter: CounterKind::shield(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever equipped creature mentors a creature, put a shield counter on that creature."),
        )
}

fn shields(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::shield())
}

/// Rule 702.134c: "mentors a creature" triggers as a mentor ability of the
/// creature resolves, about the ability's target; not on a mentor ability
/// of another creature, nor on one whose target became illegal (608.2b).
#[test]
fn rule_702_134c_mentors_a_creature_as_the_ability_resolves() {
    let s = Scenario::new()
        .permanent(P0, aegis())
        .permanent(P0, creature("Test Bearer", 3, 3, 1))
        .permanent(P0, creature("Test Other", 3, 3, 1))
        .permanent(P0, creature("Test Pupil", 2, 2, 0))
        .permanent(P0, creature("Test Novice", 1, 1, 0))
        .build();
    let id = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let (equip, bearer, other) = (id("Test Aegis"), id("Test Bearer"), id("Test Other"));
    let (pupil, novice) = (id("Test Pupil"), id("Test Novice"));
    let s = activate(
        &s,
        P0,
        equip,
        0,
        vec![Target::Object(bearer)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[bearer, other, pupil, novice], P1);
    // The other creature mentors the Novice; both of the bearer's
    // instances target the Pupil, a 2/2 the first makes a 3/3.
    while let Some(Decision::TriggerTargets { source_name, .. }) = &s.pending {
        let target = if source_name == "Test Other" {
            novice
        } else {
            pupil
        };
        s = choose_targets(&s, P0, vec![Target::Object(target)]);
    }
    assert_eq!(s.stack.len(), 3, "three mentor triggers");
    let s = resolve_all(&s);
    assert_eq!((plus_ones(&s, pupil), shields(&s, pupil)), (1, 1));
    assert_eq!((plus_ones(&s, novice), shields(&s, novice)), (1, 0));
}
