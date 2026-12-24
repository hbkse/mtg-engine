//! Exhaust (rule 702.177): "activate only once" abilities that effects can
//! recognise: exhaust mana abilities, "whenever you activate an exhaust
//! ability", "exhaust abilities ... cost {N} less", and "as though they
//! haven't been activated" while you haven't begun to activate one this
//! turn (702.177b).

use crate::common::*;
use mtg_engine::*;

fn mana(cost: &str) -> Cost {
    Cost::Mana(ManaCost::parse(cost).unwrap())
}

fn artifact(name: &str, ability: Ability) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-exhaust-{name}")), name, "{0}")
        .with_ability(ability)
}

/// "Exhaust — {0}: Add {G}{G}{G}." (no {T}, so only "once" stops a second
/// activation)
fn fount() -> CardDefinition {
    artifact(
        "Fount",
        Ability::exhaust_mana(
            vec![mana("{0}")],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 3])),
        ),
    )
}

/// "Exhaust — {cost}: You gain 1 life."
fn booster(name: &str, cost: &str) -> CardDefinition {
    artifact(
        name,
        Ability::exhaust(vec![mana(cost)], vec![], Effect::gain_life(1), false),
    )
}

/// "{1}: You gain 1 life." (not exhaust)
fn plain() -> CardDefinition {
    artifact(
        "Plain",
        Ability::activated(vec![mana("{1}")], vec![], Effect::gain_life(1)),
    )
}

/// "Whenever you activate an exhaust ability [that isn't a mana ability],
/// each opponent loses 1 life."
fn watcher(mana_abilities: bool) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-exhaust-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::exhaust_activated(Who::You, mana_abilities)),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        ))
}

fn named(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield_named(P0, name).unwrap()
}

fn fount_source(fount: ObjectId) -> Payment {
    Payment {
        mana_sources: vec![ManaSource::new(fount, 0, None)],
        ..Payment::default()
    }
}

/// Rules 702.177 / 702.177a / 605.1a / 605.3a: an exhaust mana ability adds its mana
/// at once, without the stack, and only once, whether activated on its own
/// or while paying a cost.
#[test]
fn an_exhaust_mana_ability_adds_mana_only_once() {
    let s = Scenario::new()
        .permanent(P0, fount())
        .permanent(P0, plain())
        .build();
    let (fount, plain) = (named(&s, "Fount"), named(&s, "Plain"));
    let after = activate(&s, P0, fount, 0, vec![], Payment::default()).unwrap();
    assert!(after.stack.is_empty());
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 3);
    assert!(activate(&after, P0, fount, 0, vec![], Payment::default()).is_err());

    let paid = activate(&s, P0, plain, 0, vec![], fount_source(fount)).unwrap();
    assert_eq!(paid.player(P0).mana_pool.get(ManaType::Green), 2);
    let paid = resolve_top(&paid);
    assert!(activate(&paid, P0, plain, 0, vec![], fount_source(fount)).is_err());
    assert!(activate(&paid, P0, fount, 0, vec![], Payment::default()).is_err());
}

/// Rules 702.177a / 602.2b: "whenever you activate an exhaust ability"
/// triggers for an exhaust mana ability too, not for other abilities;
/// "that isn't a mana ability" leaves the mana ability out.
#[test]
fn activating_an_exhaust_ability_is_an_event() {
    let make = |mana_abilities: bool| {
        Scenario::new()
            .permanent(P0, watcher(mana_abilities))
            .permanent(P0, fount())
            .permanent(P0, booster("Booster", "{0}"))
            .permanent(P0, plain())
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = make(true);
    let (fount, booster, plain) = (named(&s, "Fount"), named(&s, "Booster"), named(&s, "Plain"));
    // Not an exhaust ability: no trigger.
    let after = activate(&s, P0, plain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.stack.len(), 1);
    // The exhaust mana ability: its trigger waits on the stack.
    let after = activate(&s, P0, fount, 0, vec![], Payment::default()).unwrap();
    assert_eq!(after.stack.len(), 1);
    assert_eq!(resolve_top(&after).player(P1).life, 19);
    // Also while paying a cost.
    let after = activate(&s, P0, plain, 0, vec![], fount_source(fount)).unwrap();
    assert_eq!(after.stack.len(), 2);
    // The other exhaust ability: the trigger sits above it.
    let after = activate(&s, P0, booster, 0, vec![], Payment::default()).unwrap();
    assert_eq!(after.stack.len(), 2);

    let s = make(false);
    let (fount, booster) = (named(&s, "Fount"), named(&s, "Booster"));
    let after = activate(&s, P0, fount, 0, vec![], Payment::default()).unwrap();
    assert!(after.stack.is_empty(), "a mana ability doesn't count");
    let after = activate(&s, P0, booster, 0, vec![], Payment::default()).unwrap();
    assert_eq!(after.stack.len(), 2);
}

/// Rules 702.177a / 602.2b / 118.7a: "exhaust abilities of other permanents
/// you control cost {2} less": generic mana of exhaust abilities only, not
/// its own and not other abilities.
#[test]
fn exhaust_abilities_can_cost_less() {
    let scholar = CardDefinition::creature(
        OracleId::new("test-exhaust-scholar"),
        "Scholar",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::KeywordAbilitiesCostLess {
        keyword: ActivatedKeyword::Exhaust,
        filter: ObjectFilter::permanent().you_control().other(),
        amount: 2,
        for_each: None,
    }))
    .with_ability(Ability::exhaust(
        vec![mana("{2}")],
        vec![],
        Effect::gain_life(1),
        false,
    ));
    let s = Scenario::new()
        .permanent(P0, scholar)
        .permanent(P0, booster("Booster", "{3}{G}"))
        .permanent(P0, plain())
        .mana(P0, ManaType::Green, 2)
        .build();
    let (scholar, booster, plain) = (
        named(&s, "Scholar"),
        named(&s, "Booster"),
        named(&s, "Plain"),
    );
    // {3}{G} less {2}: {1}{G}.
    let after = activate(&s, P0, booster, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0);
    // Its own exhaust ability costs the full {2}; the plain one its {1}.
    let after = activate(&s, P0, scholar, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0);
    let after = activate(&s, P0, plain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 1);
}

/// A creature with "During your turn, as long as you haven't activated an
/// exhaust ability this turn, you may activate exhaust abilities as though
/// they haven't been activated."
fn refueler() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-exhaust-refueler"),
        "Refueler",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::exhaust_as_though_not_activated(),
    ))
}

/// Turn 3 (P0's), main phase, with the Booster's and the Fount's exhaust
/// abilities activated on turn 1.
fn used_last_turn(with_refueler: bool) -> GameState {
    let scenario = Scenario::new()
        .permanent(P0, fount())
        .permanent(P0, booster("Booster", "{0}"))
        .permanent(P0, plain())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let scenario = if with_refueler {
        scenario.permanent(P0, refueler())
    } else {
        scenario
    };
    let s = scenario.build();
    let (fount, booster) = (named(&s, "Fount"), named(&s, "Booster"));
    let s = activate(&s, P0, fount, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&activate(&s, P0, booster, 0, vec![], Payment::default()).unwrap());
    advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    })
}

/// Rules 702.177a-b: an effect may let exhaust abilities be activated
/// again, during your turn, as long as you haven't activated one this
/// turn.
#[test]
fn exhaust_abilities_may_be_activated_as_though_they_havent_been() {
    let s = used_last_turn(false);
    let booster = named(&s, "Booster");
    assert!(activate(&s, P0, booster, 0, vec![], Payment::default()).is_err());

    let s = used_last_turn(true);
    let booster = named(&s, "Booster");
    let again = resolve_top(&activate(&s, P0, booster, 0, vec![], Payment::default()).unwrap());
    // Now one was activated this turn: no more.
    assert!(activate(&again, P0, booster, 0, vec![], Payment::default()).is_err());
    let fount = named(&again, "Fount");
    assert!(activate(&again, P0, fount, 0, vec![], Payment::default()).is_err());
    // The exhaust mana ability again on its own, for a non-exhaust ability.
    let plain = named(&s, "Plain");
    let fount = named(&s, "Fount");
    assert!(activate(&s, P0, plain, 0, vec![], fount_source(fount)).is_ok());

    // Not during the opponent's turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = act(&s, GameAction::pass(P1));
    assert!(s.priority == Some(P0));
    let booster = named(&s, "Booster");
    assert!(activate(&s, P0, booster, 0, vec![], Payment::default()).is_err());
}

/// Rule 702.177b: "haven't activated" means "haven't begun to activate": an
/// exhaust mana ability activated while paying for an exhaust ability
/// doesn't get the permission (the other one has begun).
#[test]
fn an_exhaust_ability_being_activated_has_begun() {
    let s = used_last_turn(true);
    let (fount, plain) = (named(&s, "Fount"), named(&s, "Plain"));
    // Paying for a 3-mana exhaust ability with the Fount again: refused.
    let pricey = booster("Pricey", "{3}");
    let s = Scenario::new().permanent(P0, pricey).add_to(&s);
    let pricey = named(&s, "Pricey");
    assert!(activate(&s, P0, pricey, 0, vec![], fount_source(fount)).is_err());
    // Paying for an ability that isn't exhaust: allowed.
    assert!(activate(&s, P0, plain, 0, vec![], fount_source(fount)).is_ok());
}
