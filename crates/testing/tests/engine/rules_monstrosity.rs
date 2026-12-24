//! Monstrosity (rule 701.37): "[cost]: Monstrosity N" puts N +1/+1
//! counters on a permanent that isn't monstrous and makes it monstrous;
//! "when this becomes monstrous" abilities trigger, reading N as X
//! (701.37c).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A 2/2 with "{0}: Monstrosity 3." and "When this creature becomes
/// monstrous, you gain life equal to X" (701.37c: the N), plus flying as
/// long as it's monstrous.
fn monster(monstrosity: Ability) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-monster"),
        "Test Monster",
        "{0}",
        &["Beast"],
        2,
        2,
    )
    .with_ability(monstrosity)
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("When this creature becomes monstrous, you gain X life."),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().monstrous(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}

fn activate_monstrosity(s: &GameState, id: ObjectId, x: u32) -> GameState {
    let i = ability_index(s, id, "Monstrosity");
    let s = apply(
        s,
        GameAction::activate(P0, id, i)
            .payment(Payment::from_pool())
            .x(x)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    resolve_all(&s)
}

fn is_monstrous(s: &GameState, id: ObjectId) -> bool {
    s.objects_matching(&ObjectFilter::permanent().monstrous(true), P0, None)
        .contains(&id)
}

/// Rules 701.37a-b: the first activation puts three +1/+1 counters on it
/// and makes it monstrous (the trigger sees N = 3); the second does
/// nothing, so nothing triggers.
#[test]
fn rule_701_37a_monstrosity_happens_once() {
    let s = Scenario::new()
        .permanent(P0, monster(Ability::monstrosity(3, "{0}")))
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Monster").unwrap();
    assert!(!s.has_keyword(id, Keyword::Flying));
    let s = activate_monstrosity(&s, id, 0);
    assert_eq!(s.power(id), Some(5));
    assert!(is_monstrous(&s, id));
    assert!(
        s.has_keyword(id, Keyword::Flying),
        "as long as it's monstrous"
    );
    assert_eq!(s.player(P0).life, 23);
    let s = activate_monstrosity(&s, id, 0);
    assert_eq!(s.power(id), Some(5), "no more counters");
    assert_eq!(s.player(P0).life, 23, "it didn't become monstrous again");
}

/// Rules 701.37a / 701.37c / 107.3a: "Monstrosity X": X is announced as
/// it's activated; that many counters, and the trigger's X is the same.
#[test]
fn rule_701_37c_monstrosity_x_is_the_x_of_its_triggers() {
    let s = Scenario::new()
        .permanent(P0, monster(Ability::monstrosity_x("{X}{X}")))
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Monster").unwrap();
    let s = activate_monstrosity(&s, id, 4);
    assert_eq!(s.power(id), Some(6));
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 701.37b / 400.7: a permanent that left the battlefield before
/// its monstrosity ability resolved doesn't become monstrous, so nothing
/// triggers.
#[test]
fn rule_701_37b_monstrous_is_a_designation_of_the_permanent() {
    let s = Scenario::new()
        .permanent(P0, monster(Ability::monstrosity(3, "{0}")))
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Monster").unwrap();
    let i = ability_index(&s, id, "Monstrosity");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 20, "nothing became monstrous");
}

/// Rules 701.37c / 601.2d / 603.3d: "it deals X damage divided as you
/// choose among any number of target creatures your opponents control":
/// the X of the monstrosity is known as the trigger is put on the stack.
#[test]
fn rule_701_37c_a_divided_x_from_the_monstrosity() {
    let polukranos = CardDefinition::creature(
        OracleId::new("test-hydra"),
        "Test Hydra",
        "{0}",
        &["Hydra"],
        5,
        5,
    )
    .with_ability(Ability::monstrosity_x("{X}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![
                TargetSpec::creature()
                    .opponent_controls()
                    .divided_amount(Amount::EventAmount)
                    .any_number(),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("When this creature becomes monstrous, it deals X damage divided as you choose among any number of target creatures your opponents control."),
    );
    let s = Scenario::new()
        .permanent(P0, polukranos)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Hydra").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, id, "Monstrosity");
    let s = apply(
        &s,
        GameAction::activate(P0, id, i)
            .payment(Payment::from_pool())
            .x(5)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let choose = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(Target::Object).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose(vec![giant, bears]).is_err(), "two of five");
    let s = resolve_top(&choose(vec![giant, giant, giant, bears, bears]).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}
