//! Triggered abilities (rule 603): abilities that trigger additional times
//! (603.2d), abilities that trigger on another ability triggering (603.2),
//! and delayed triggered abilities with a stated duration, their own
//! targets, or "on your next turn" (603.7), and reflexive triggered
//! abilities referring to what created them (603.12).

use crate::common::*;

use mtg_engine::ability::SpellAbility;

use crate::cards::ids::*;

use mtg_engine::stack::StackSource;

use mtg_engine::state::DelayedAt;

use mtg_engine::*;

/// "If a triggered ability of a [filter] triggers, that ability triggers an
/// additional time."
fn doubler(name: &str, sources: ObjectFilter, cause: Option<EventFilter>) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(name), name, "{2}").with_ability(Ability::Static(
        StaticAbility::TriggersAdditionalTime { sources, cause },
    ))
}

/// A 2/2 of this creature type with "whenever you cast a spell, you gain 1
/// life" and "when this creature dies, you gain 1 life".
fn gainer(name: &str, subtype: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", &[subtype], 2, 2)
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::when_dies(Effect::gain_life(1)))
}

fn abilities_on_stack(s: &GameState) -> usize {
    s.stack
        .iter()
        .filter(|e| matches!(e.source, StackSource::Ability { .. }))
        .count()
}

fn bolt_own(s: &GameState, target: ObjectId) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
}

/// Rule 603.2d: a Ninja's ability triggers twice; another creature's once;
/// a second such effect adds one more.
#[test]
fn a_triggered_ability_triggers_an_additional_time() {
    let ninjas = ObjectFilter::creature().subtype("Ninja").you_control();
    let s = Scenario::new()
        .permanent(P0, doubler("Dojo", ninjas.clone(), None))
        .permanent(P0, gainer("Test Ninja", "Ninja"))
        .permanent(P0, gainer("Test Rat", "Rat"))
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&s), 3, "Ninja twice, Rat once");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .permanent(P0, doubler("Dojo", ninjas.clone(), None))
        .permanent(P0, doubler("Other Dojo", ninjas, None))
        .permanent(P0, gainer("Test Ninja", "Ninja"))
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&s), 3, "one more for each effect");
}

/// Rules 603.2d / 603.10a: a leaves-the-battlefield ability of a Ninja that
/// died triggers an additional time (it was a Ninja you controlled as it
/// last existed); an opponent's Ninja isn't "a Ninja you control".
#[test]
fn a_dies_ability_looks_back_for_the_additional_time() {
    let ninjas = ObjectFilter::creature().subtype("Ninja").you_control();
    let s = Scenario::new()
        .permanent(P0, doubler("Dojo", ninjas, None))
        .permanent(P0, gainer("Test Ninja", "Ninja"))
        .permanent(P1, gainer("Their Ninja", "Ninja"))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ninja = s.find_on_battlefield_named(P0, "Test Ninja").unwrap();
    let s = bolt_own(&s, ninja);
    let s = advance_until(&s, |s| s.stack.is_empty());
    // Two for the cast trigger, two for the dies trigger.
    assert_eq!(s.player(P0).life, 24);

    let s = Scenario::new()
        .permanent(
            P0,
            doubler(
                "Dojo",
                ObjectFilter::creature().subtype("Ninja").you_control(),
                None,
            ),
        )
        .permanent(P1, gainer("Their Ninja", "Ninja"))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield_named(P1, "Their Ninja").unwrap();
    let s = bolt_own(&s, theirs);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P1).life, 21, "once: not a Ninja P0 controls");
}

/// Rule 603.2d under "as long as" (rule 611.3a): no additional time while
/// the condition is false.
#[test]
fn a_conditional_additional_trigger() {
    let st = StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::creature().you_control(),
        cause: None,
    };
    let never = Condition::AmountAtLeast {
        amount: Amount::LifeOf(PlayerRef::Controller),
        n: 100,
    };
    let bifur = CardDefinition::enchantment(OracleId::new("cond"), "Cond", "{1}")
        .with_ability(Ability::as_long_as(never, st));
    let s = Scenario::new()
        .permanent(P0, bifur)
        .permanent(P0, gainer("Test Ninja", "Ninja"))
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&s), 1);
}

/// Rule 603.2d: "if a permanent entering the battlefield causes a triggered
/// ability of a permanent you control to trigger": an enters trigger
/// triggers twice, a cast trigger once.
#[test]
fn only_abilities_an_entering_permanent_caused_trigger_again() {
    let watcher = CardDefinition::creature(OracleId::new("watcher"), "Watcher", "{1}", &[], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(
            P0,
            doubler(
                "Vocalist",
                ObjectFilter::permanent().you_control(),
                Some(EventFilter::enters(ObjectFilter::permanent())),
            ),
        )
        .permanent(P0, watcher)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(abilities_on_stack(&s), 1, "the cast trigger once");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23, "1 for the cast, 2 for the entering");
}

/// Rule 603.2d: the cause is an event pattern: "if a land or Bird you
/// control entering the battlefield causes a triggered ability of a
/// permanent you control to trigger": a land entering doubles a "whenever a
/// permanent you control enters" ability, a non-Bird creature doesn't.
#[test]
fn only_the_named_kind_of_entering_permanent_causes_an_additional_time() {
    let land_or_bird = ObjectFilter::permanent().you_control().any_of(vec![
        ObjectFilter::permanent().with_type(CardType::Land),
        ObjectFilter::permanent().subtype("Bird"),
    ]);
    let watcher = CardDefinition::enchantment(OracleId::new("watcher"), "Watcher", "{1}")
        .with_ability(Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control()),
            vec![],
            Effect::gain_life(1),
        ));
    let bird = CardDefinition::creature(OracleId::new("bird"), "Test Bird", "{0}", &["Bird"], 1, 1);
    let s = Scenario::new()
        .permanent(
            P0,
            doubler(
                "Chocobo",
                ObjectFilter::permanent().you_control(),
                Some(EventFilter::enters(land_or_bird)),
            ),
        )
        .permanent(P0, watcher)
        .hand(P0, &[FOREST, BEAR_CUB])
        .card_in_hand(P0, bird)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(abilities_on_stack(&s), 2, "a land entering: twice");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 22);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23, "a Bear entering: once");
    let s = cast(&s, P0, &OracleId::new("bird"), vec![], Payment::from_pool());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 25, "a Bird entering: twice");
}

/// Rules 603.2d / 114.4: "if a creature dying causes a triggered ability of
/// this creature or an emblem you own to trigger": the emblem's dies
/// ability triggers twice, its cast ability once.
#[test]
fn a_dying_creature_makes_an_emblems_ability_trigger_again() {
    let emblem_maker = CardDefinition::sorcery(OracleId::new("maker"), "Emblem Maker", "{0}")
        .spell(
            vec![],
            Effect::CreateEmblem {
                abilities: vec![
                    Ability::triggered(
                        Trigger::dies(ObjectFilter::creature()),
                        vec![],
                        Effect::gain_life(1),
                    ),
                    Ability::triggered(
                        Trigger::you_cast(ObjectFilter::spell()),
                        vec![],
                        Effect::gain_life(1),
                    ),
                ],
                player: PlayerRef::Controller,
            },
        );
    let masamune = doubler(
        "Masamune",
        ObjectFilter::emblem().you_own(),
        Some(EventFilter::dies(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .permanent(P0, masamune)
        .card_in_hand(P0, emblem_maker)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("maker"),
        vec![],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&s), 1, "the cast ability once");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23, "1 for the cast, 2 for the dying");
}

/// Rules 603.2d / 603.10a: a creature with "if a creature dying causes a
/// triggered ability of this creature to trigger, that ability triggers an
/// additional time" looks back as it dies: its own dies ability triggers
/// twice.
#[test]
fn a_dying_creatures_own_additional_time_applies_to_its_dies_ability() {
    let creature = CardDefinition::creature(OracleId::new("self"), "Self", "{1}", &[], 2, 2)
        .with_ability(Ability::when_dies(Effect::gain_life(1)))
        .with_ability(Ability::Static(
            StaticAbility::triggers_additional_time_caused_by(
                ObjectFilter::attached_self(),
                EventFilter::dies(ObjectFilter::creature()),
            ),
        ));
    let s = Scenario::new()
        .permanent(P0, creature)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Self").unwrap();
    let s = bolt_own(&s, me);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 603.2d / 611.2 / 613.1f: "if a triggered ability of that creature
/// triggers, that ability triggers an additional time" from a resolved
/// ability (Lwaxana Troi, Charming Guest) is an effect that applies to the
/// creature, not an ability it gains: the creature losing all abilities
/// and then gaining a triggered ability later still has that ability
/// trigger twice; another creature's triggers once.
#[test]
fn a_resolved_additional_time_effect_survives_losing_all_abilities() {
    let echo = CardDefinition::sorcery(OracleId::new("echo"), "Echo", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::triggers_additional_time(
                ObjectFilter::creature().with(Predicate::IsTarget(0)),
            ),
        ),
    );
    let cast_trigger = || {
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::gain_life(1),
        )
    };
    let blank = CardDefinition::sorcery(OracleId::new("blank"), "Blank", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            Effect::gain_ability(Objects::Target(0), cast_trigger()),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, gainer("Test Guest", "Human"))
        .permanent(P0, gainer("Test Other", "Rat"))
        .card_in_hand(P0, echo)
        .card_in_hand(P0, blank)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let guest = s.find_on_battlefield_named(P0, "Test Guest").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let play = |s: &GameState, name: &str| {
        let s = cast(
            s,
            P0,
            &OracleId::new(name),
            vec![Target::Object(guest)],
            Payment::from_pool(),
        );
        advance_until(&s, |s| s.stack.is_empty())
    };
    let s = play(&s, "echo");
    let doubled = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&doubled), 3, "the target's twice");
    let s = play(&s, "blank");
    let s = bolt_own(&s, bear);
    assert_eq!(
        abilities_on_stack(&s),
        3,
        "its regained ability still triggers twice"
    );
}

/// Saved states from before the cause was an event pattern wrote
/// `"entering": true` / `false`; they still load, as "a permanent entering
/// the battlefield" and no cause.
#[test]
fn an_old_entering_flag_still_loads_as_the_entering_cause() {
    let sources = serde_json::to_value(ObjectFilter::permanent().you_control()).unwrap();
    let old = |entering: bool| {
        serde_json::json!({
            "TriggersAdditionalTime": { "sources": sources, "entering": entering }
        })
    };
    let st: StaticAbility = serde_json::from_value(old(true)).unwrap();
    assert_eq!(
        st,
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::enters(ObjectFilter::permanent()),
        )
    );
    let st: StaticAbility = serde_json::from_value(old(false)).unwrap();
    assert_eq!(
        st,
        StaticAbility::triggers_additional_time(ObjectFilter::permanent().you_control())
    );
    let round = serde_json::to_value(&st).unwrap();
    assert_eq!(serde_json::from_value::<StaticAbility>(round).unwrap(), st);
}

/// Rule 603.2d: it doesn't apply to delayed triggered abilities an object's
/// abilities create.
#[test]
fn delayed_triggers_dont_trigger_an_additional_time() {
    let delayer = CardDefinition::sorcery(OracleId::new("delayer"), "Delayer", "{0}").with_ability(
        Ability::Spell(SpellAbility::new(
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::you_cast(ObjectFilter::spell()))),
                Effect::gain_life(1),
            ),
        )),
    );
    let s = Scenario::new()
        .permanent(
            P0,
            doubler("Doubler", ObjectFilter::permanent().you_control(), None),
        )
        .card_in_hand(P0, delayer)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("delayer"),
        vec![],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&s), 1);
}

/// Rule 603.2: a triggered ability triggering is an event; "whenever a
/// creature you control attacking causes a triggered ability of that
/// creature to trigger, copy that ability" (707.10) copies it.
#[test]
fn an_ability_triggers_on_another_ability_triggering() {
    let attacker = CardDefinition::creature(OracleId::new("att"), "Attacker", "{1}", &[], 2, 2)
        .with_ability(Ability::when_attacks(Effect::gain_life(1)))
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::gain_life(10),
        ));
    let ascension = CardDefinition::enchantment(OracleId::new("asc"), "Ascension", "{1}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityTriggered)
                    .source(ObjectFilter::creature().you_control())
                    .with(EventPredicate::CausedBy {
                        kind: EventKind::Attacked,
                        about_source: true,
                    }),
            ),
            vec![],
            Effect::CopyAbility {
                target: Objects::Triggering,
            },
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, attacker)
        .permanent(P0, ascension)
        .build();
    let a = s.find_on_battlefield_named(P0, "Attacker").unwrap();
    let s = attack(&s, P0, &[a], P1);
    assert_eq!(abilities_on_stack(&s), 2);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 22, "the attack trigger and its copy");
}

/// Rule 603.2: the ability triggering wasn't caused by attacking, so it
/// doesn't match.
#[test]
fn caused_by_checks_the_triggering_event() {
    let attacker = CardDefinition::creature(OracleId::new("att"), "Attacker", "{1}", &[], 2, 2)
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::gain_life(1),
        ));
    let ascension = CardDefinition::enchantment(OracleId::new("asc"), "Ascension", "{1}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::AbilityTriggered).with(
                EventPredicate::CausedBy {
                    kind: EventKind::Attacked,
                    about_source: true,
                },
            )),
            vec![],
            Effect::CopyAbility {
                target: Objects::Triggering,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, attacker)
        .permanent(P0, ascension)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt_own(&s, bear);
    assert_eq!(abilities_on_stack(&s), 1);
}

/// Rules 603.2b / 303.4: "at the beginning of the upkeep of enchanted
/// creature's controller" triggers in the upkeep of whoever controls the
/// enchanted creature, not of the Aura's controller; "that player" is the
/// one whose upkeep it is (Super Intelligence).
#[test]
fn a_step_trigger_of_the_enchanted_creatures_controller() {
    let at_p1_upkeep = |host: PlayerId| {
        let s = Scenario::new()
            .turn(3)
            .step(Step::End)
            .battlefield(host, &[BEAR_CUB])
            .attached(P0, &SUPER_INTELLIGENCE, host, &BEAR_CUB)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep
        })
    };
    let s = at_p1_upkeep(P1);
    assert_eq!(s.stack.len(), 1, "the opponent's creature: their upkeep");
    let hand = s.player(P1).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), hand + 1, "that player draws");
    let s = at_p1_upkeep(P0);
    assert!(s.stack.is_empty(), "your creature: not their upkeep");
}

fn sorcery(id: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(id), id, "{0}")
        .with_ability(Ability::Spell(SpellAbility::new(targets, effect)))
}

/// Rules 603.7b / 603.3d: "whenever you attack this turn, target creature
/// you control gets +1/+1 until end of turn": it triggers each time, its
/// target chosen as it goes on the stack, and ends with the turn.
#[test]
fn a_delayed_whenever_this_turn_with_its_own_target() {
    let roads = sorcery(
        "roads",
        vec![],
        Effect::delayed_targeting(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::attack(Who::You, 1))),
            vec![TargetSpec::creature().you_control()],
            Effect::pump(0, 1, 1),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, roads)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("roads"),
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.delayed_triggers.len(), 1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    // Rule 603.7b: it lasts only this turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.delayed_triggers.is_empty());
}

/// Rules 603.7b / 603.7c / 603.3d: "choose target creature. When that
/// creature dies this turn, [target land you control becomes ...]": its own
/// target is chosen when it triggers, after the creature it was created
/// about; unused, it ends with the turn.
#[test]
fn a_delayed_trigger_this_turn_with_its_own_target() {
    let fissure = |id: &str| {
        sorcery(
            id,
            vec![TargetSpec::creature()],
            Effect::delayed_targeting(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                        .you_control(),
                ],
                Effect::earthbend(0, 4),
            )
            .this_turn(),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, fissure("fissure"))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("fissure"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&bolt_own(&s, bear));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(forest), Some(4));

    // Unused, it ends in the cleanup step.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, fissure("fissure"))
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("fissure"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.delayed_triggers.is_empty());
}

/// Rules 603.7 / 603.7c: "when you next cast a creature spell this turn, copy
/// it", created by a triggered ability about an object of its own (the
/// permanent that entered): the delayed ability's `Objects::Triggering` is the
/// spell cast.
#[test]
fn when_you_next_cast_the_spell_comes_first() {
    let copier = CardDefinition::enchantment(OracleId::new("copier"), "Copier", "{0}")
        .with_ability(Ability::when_enters(Effect::delayed(
            DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Creature)),
            Effect::copy_spell(Objects::Triggering),
        )));
    let s = Scenario::new()
        .card_in_hand(P0, copier)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &OracleId::new("copier"),
        vec![],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty() && s.delayed_triggers.len() == 1);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the spell and the copy trigger");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(
        s.permanents().filter(|o| o.card.name == "Bear Cub").count(),
        2
    );
}

/// Rule 603.7a: "at the beginning of the end step on your next turn": not
/// this turn's end step, nor an opponent's, but the next one of yours.
#[test]
fn a_delayed_trigger_on_your_next_turn() {
    let later = sorcery(
        "later",
        vec![],
        Effect::delayed(DelayedAt::EndStepOfYourNextTurn, Effect::gain_life(3)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, later)
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("later"),
        vec![],
        Payment::from_pool(),
    ));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| s.turn.number == turn + 2);
    assert_eq!(s.player(P0).life, 20, "not this turn's nor the opponent's");
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.delayed_triggers.is_empty());
}

/// Rule 701.25a: "surveil X" with X determined as it resolves (here the X
/// paid for the spell).
#[test]
fn surveil_x_looks_at_x_cards() {
    let spell = CardDefinition::instant(OracleId::new("test-surveil-x"), "Test Surveil", "{X}{U}")
        .spell(vec![], Effect::Surveil(Amount::X));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[SWAMP, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let id = OracleId::new("test-surveil-x");
    let s = resolve_top(&cast_x(&s, P0, &id, vec![], 2, Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2);
}

/// Rule 701.66b: "whenever you earthbend" triggers as the earthbend's
/// delayed triggered ability is created (`GameEvent::Bent`, which the
/// history records for "if you've earthbent this turn").
#[test]
fn earthbending_is_an_event() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-bend-watcher"), "Watcher", "{G}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::bent(Who::You, Bending::Earth)),
            vec![],
            Effect::draw(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[ROCKALANCHE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROCKALANCHE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::Bent {
            player: P0,
            bending: Bending::Earth
        }
    )));
    assert_eq!(s.stack.len(), 1, "the earthbend trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Rules 603.12 / 113.7a: "sacrifice this enchantment. When you do, ...":
/// the reflexive ability's source is the enchantment as it last existed, so
/// it's shown with its name.
#[test]
fn a_reflexive_trigger_after_its_source_is_sacrificed_has_its_name() {
    let plan = CardDefinition::enchantment(OracleId::new("test-plan"), "Scheme", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::gain_life(1)),
                },
            ]),
        ));
    let s = Scenario::new().permanent(P0, plan).build();
    let plan = s.find_on_battlefield_named(P0, "Scheme").unwrap();
    let s = resolve_top(&activate(&s, P0, plan, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let StackSource::Ability { source_name, .. } = &s.stack[0].source else {
        panic!("an ability");
    };
    assert_eq!(source_name, "Scheme");
}

/// Rules 603.12 / 400.7 / 115.1: "you may sacrifice this. When you do,
/// return another target permanent card from your graveyard to your hand":
/// the reflexive ability's targets are described by its parent's
/// resolution ("the sacrificed permanent", `Predicate::Last`), so the card
/// the sacrificed permanent became can't be targeted.
#[test]
fn a_reflexive_trigger_target_excludes_what_its_parent_sacrificed() {
    let vault = CardDefinition::enchantment(OracleId::new("test-vault"), "Test Vault", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .any_type(&[CardType::Creature, CardType::Enchantment])
                            .except(
                                ObjectFilter::card_in_graveyard()
                                    .among(Objects::Called(Name::PAID)),
                            ),
                    )],
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                })),
                otherwise: None,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, vault)
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let vault = s.find_on_battlefield_named(P0, "Test Vault").unwrap();
    let s = resolve_top(&activate(&s, P0, vault, 0, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![vault]);
    let sacrificed = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Vault")
        .unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(sacrificed)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not the sacrificed card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Rules 603.12 / 608.2h / 107.3c: "X is [amount]. When you do, destroy
/// target creature with toughness X or less / power X or greater": the
/// reflexive ability's target restrictions read the X its parent set, for
/// power and toughness as for mana value.
#[test]
fn a_reflexive_trigger_target_reads_its_parents_x_for_power_and_toughness() {
    let giant =
        CardDefinition::creature(OracleId::new("test-giant"), "Test Giant", "{0}", &[], 3, 3);
    for (filter, legal_is_bear) in [
        (
            ObjectFilter::creature().max_toughness_amount(Amount::X),
            true,
        ),
        (ObjectFilter::creature().min_power_amount(Amount::X), false),
    ] {
        let source =
            CardDefinition::enchantment(OracleId::new("test-sentence"), "Test Sentence", "{0}")
                .with_ability(Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                    vec![],
                    Effect::seq(vec![
                        Effect::SetX(if legal_is_bear {
                            Amount::Fixed(2)
                        } else {
                            Amount::Fixed(3)
                        }),
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(filter.clone())],
                            effect: Box::new(Effect::Destroy(Objects::Target(0))),
                        },
                    ]),
                ));
        let s = Scenario::new()
            .permanent(P0, source)
            .permanent(P1, giant.clone())
            .battlefield(P1, &[BEAR_CUB])
            .build();
        let source = s.find_on_battlefield_named(P0, "Test Sentence").unwrap();
        let giant = s.find_on_battlefield_named(P1, "Test Giant").unwrap();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
        assert!(
            matches!(s.pending, Some(Decision::TriggerTargets { .. })),
            "{:?}",
            s.pending
        );
        let (legal, illegal) = if legal_is_bear {
            (bear, giant)
        } else {
            (giant, bear)
        };
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(legal)]));
        assert!(s.object(legal).is_none(), "destroyed");
        assert!(s.object(illegal).is_some());
    }
}

/// Rule 603.12 (like 603.7c for delayed abilities): a reflexive triggered
/// ability refers to its parent's targets, which follow its own: "Choose
/// target creature. When you do, that creature deals damage equal to its power
/// to target creature."
#[test]
fn a_reflexive_trigger_refers_to_its_parents_targets() {
    let strike = sorcery(
        "strike",
        vec![TargetSpec::creature()],
        Effect::ReflexiveTrigger {
            targets: vec![TargetSpec::creature()],
            effect: Box::new(Effect::DealDamage {
                from: Objects::Target(1),
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Target(1),
                    what: Quantity::Power,
                },
            }),
        },
    );
    let giant =
        CardDefinition::creature(OracleId::new("test-giant"), "Test Giant", "{0}", &[], 3, 3);
    let s = Scenario::new()
        .card_in_hand(P0, strike)
        .permanent(P0, giant)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let giant = s.find_on_battlefield_named(P0, "Test Giant").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("strike"),
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "3 damage");
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Rule 603.4: an intervening "if" may ask about the player the ability
/// triggered on: "Whenever an opponent loses life, if that player has two
/// or fewer cards in hand, you gain 1 life" counts that opponent's hand
/// (not the active player's), both as it triggers and as it resolves.
#[test]
fn an_intervening_if_about_the_triggering_player() {
    let watcher = || {
        CardDefinition::enchantment(OracleId::new("test-hand-watcher"), "Hand Watcher", "{0}")
            .with_ability(Ability::triggered_if(
                Trigger::On(EventFilter::life_lost(Who::Opponent)),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .owned_by(ControllerFilter::TriggeringPlayer),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 3,
                })),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ))
    };
    for (cards, gained) in [(2usize, 1), (3, 0)] {
        let drain = sorcery(
            "drain",
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        );
        let s = Scenario::new()
            .permanent(P0, watcher())
            .card_in_hand(P0, drain)
            .unknown_hand(P1, cards)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("drain"),
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), gained as usize, "{cards} cards in hand");
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P0).life, 20 + gained, "{cards} cards in hand");
    }
}

/// Rules 603.3d / 115.1 / 310.9e: "that player" in a trigger's target
/// restriction is bound as it's put on the stack anywhere in the filter:
/// "Whenever an opponent loses life, destroy target planeswalker that
/// player controls or battle that player protects" may target that
/// opponent's planeswalker or the battle they protect (a Siege its
/// controller controls), not the controller's own planeswalker.
#[test]
fn that_player_inside_an_any_of_target_restriction() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-pw-watcher"), "PW Watcher", "{0}")
            .with_ability(Ability::triggered(
                Trigger::On(EventFilter::life_lost(Who::Opponent)),
                vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .triggering_player_controls(),
                ObjectFilter::permanent()
                    .with_type(CardType::Battle)
                    .protected_by(ControllerFilter::TriggeringPlayer),
            ]))],
                Effect::Destroy(Objects::Target(0)),
            ));
    let siege = CardDefinition::battle(
        OracleId::new("test-pw-siege"),
        "PW Siege",
        "{2}{W}",
        &["Siege"],
        3,
    );
    let drain = sorcery(
        "drain",
        vec![TargetSpec::player()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, siege)
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .card_in_hand(P0, drain)
        .build();
    let battle = s
        .permanents()
        .find(|o| o.card.name == "PW Siege")
        .unwrap()
        .id;
    let jace = |p: PlayerId| {
        s.permanents()
            .find(|o| o.controller == p && o.card.name == "Test Jace")
            .unwrap()
            .id
    };
    let (mine, theirs) = (jace(P0), jace(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("drain"),
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected the trigger's targets, got {:?}",
        s.pending
    );
    let pick = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        pick(mine).is_err(),
        "my own planeswalker isn't that player's"
    );
    assert!(pick(battle).is_ok(), "the battle that player protects");
    let s = resolve_top(&pick(theirs).unwrap());
    assert!(s.object(theirs).is_none());
}

/// Rules 603.12 / 603.3d: a reflexive ability of a triggered ability keeps
/// the player its parent triggered on: "Whenever an opponent loses life,
/// ... When you do, destroy target creature that player controls" can
/// target only that opponent's creatures, not another opponent's.
#[test]
fn a_reflexive_trigger_targets_what_its_parents_triggering_player_controls() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::life_lost(Who::Opponent)),
            vec![],
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(
                    ObjectFilter::creature().triggering_player_controls(),
                )],
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        ));
    let drain = sorcery(
        "drain",
        vec![TargetSpec::player()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let p2 = PlayerId(2);
    let s = Scenario::new()
        .players(3)
        .permanent(P0, watcher)
        .card_in_hand(P0, drain)
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(p2, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(p2, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("drain"),
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // The "whenever" ability resolves and its reflexive ability triggers.
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {}
        other => panic!("expected the reflexive ability's targets, got {other:?}"),
    }
    let e = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(lions)],
        },
        &ApplyFlags::NONE,
    );
    assert!(
        e.is_err(),
        "the other opponent's creature isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Rule 603.12 (like 603.7c): the objects the instruction before "when you
/// do" moved or created are the reflexive ability's too: "Create an
/// Equipment token. When you do, attach it to target creature you
/// control."
#[test]
fn a_reflexive_trigger_refers_to_what_its_parent_created() {
    let blade = CardDefinition::artifact_token("Test Blade", &["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0));
    let forge = sorcery(
        "forge",
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(blade, 1).named("created"),
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature().you_control()],
                effect: Box::new(Effect::Attach {
                    what: Objects::named("created"),
                    to: Objects::Target(0),
                }),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, forge)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("forge"),
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let blade = s.find_on_battlefield_named(P0, "Test Blade").unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn one_trigger_for_either_of_two_patterns_in_one_batch() {
    // Rule 603.2c: "whenever combat damage is dealt to you or a planeswalker
    // you control" triggers once for the combat damage step, however many
    // of the events match either pattern.
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::OneOrMore(EventFilter::player_dealt_damage(Who::You, Some(true))),
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::DamageDealt)
                            .with(EventPredicate::Combat(true))
                            .object(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Planeswalker)
                                    .you_control(),
                            ),
                    ),
                ]),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever combat damage is dealt to you or a planeswalker you control, you gain 1 life."),
        );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, watcher)
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attackers = vec![
        AttackDeclaration {
            attacker: cub,
            target: AttackTarget::Planeswalker(ajani),
        },
        AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Player(P0),
        },
    ];
    let s = act(&s, GameAction::declare_attackers(P1, attackers).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn a_delayed_trigger_fixes_that_creature_in_what_happened_this_turn() {
    // Rule 603.7c: "whenever a creature dealt damage by that creature dies
    // this turn": "that creature" is the target as the delayed trigger is
    // created, inside the "dealt damage this turn" description too.
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{0}",
        &["Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: Test Pinger deals 1 damage to any target."),
    );
    let watch = CardDefinition::instant(OracleId::new("test-watch"), "Test Watch", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Delayed {
            at: DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                ObjectFilter::creature().events_this_turn(
                    EventFilter::new(EventKind::DamageDealt).source(
                        ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                    ),
                    EventRole::Object,
                ),
            ))),
            effect: Box::new(Effect::gain_life(1)),
            targets: vec![],
            this_turn: true,
        },
    );
    let s = Scenario::new()
        .permanent(P0, pinger)
        .card_in_hand(P0, watch)
        .battlefield(P1, &[LLANOWAR_ELVES, BIRDS_OF_PARADISE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let birds = s.find_on_battlefield(P1, &BIRDS_OF_PARADISE).unwrap();
    let watch = s.find_in_hand_named(P0, "Test Watch").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            watch,
            vec![Target::Object(pinger)],
            Payment::default(),
        )
        .unwrap(),
    );
    // A creature it didn't damage dies: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(birds)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Object(elves)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "the damaged creature died");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 603.7c / 603.10a: "whenever a creature dealt damage this way dies
/// this turn" looks back at each of those permanents as it dies, whatever
/// kills it and however often, and at no other creature.
#[test]
fn rule_603_7c_a_delayed_trigger_on_the_named_creatures_dying() {
    let sting = CardDefinition::instant(OracleId::new("test-sting"), "Test Sting", "{0}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(1),
            }
            .named("damaged"),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                ))),
                Effect::gain_life(1),
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, sting)
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS, BIRDS_OF_PARADISE])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let on_battlefield = |card: &OracleId| s.find_on_battlefield(P1, card).unwrap();
    let elves = on_battlefield(&LLANOWAR_ELVES);
    let bears = on_battlefield(&GRIZZLY_BEARS);
    let birds = on_battlefield(&BIRDS_OF_PARADISE);
    let sting = s.find_in_hand_named(P0, "Test Sting").unwrap();
    let targets = vec![Target::Object(elves), Target::Object(bears)];
    let s = resolve_top(&cast_from(&s, P0, sting, targets, Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "the Elves died of the damage");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let bolt = |s: &GameState, at| {
        let targets = vec![Target::Object(at)];
        resolve_top(&cast(s, P0, &LIGHTNING_BOLT, targets, Payment::from_pool()))
    };
    let s = bolt(&s, birds);
    assert!(
        s.stack.is_empty(),
        "the Birds weren't dealt damage this way"
    );
    let s = bolt(&s, bears);
    assert_eq!(s.stack.len(), 1, "the Bears died later this turn");
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// A `{0}` instant: for `players`, "at the beginning of the next end step,
/// that player loses `n` life".
fn delayed_loss(name: &str, players: PlayerRef, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}").spell(
        vec![],
        Effect::ForEachPlayer {
            players,
            effect: Box::new(Effect::Delayed {
                at: DelayedAt::NextEndStep,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Fixed(n),
                }),
                targets: vec![],
                this_turn: false,
            }),
        },
    )
}

#[test]
fn a_delayed_trigger_remembers_that_player() {
    // Rule 603.7c: a delayed triggered ability created for "that player"
    // refers to that player when it triggers; 102.1: the active player is
    // the one whose turn it is as the spell resolves.
    let s = Scenario::new()
        .card_in_hand(P0, delayed_loss("Each Loses", PlayerRef::EachPlayer, 1))
        .card_in_hand(P0, delayed_loss("Active Loses", PlayerRef::ActivePlayer, 2))
        .build();
    let each = s.find_in_hand_named(P0, "Each Loses").unwrap();
    let active = s.find_in_hand_named(P0, "Active Loses").unwrap();
    let s = resolve_top(&cast_from(&s, P0, each, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast_from(&s, P0, active, vec![], Payment::default()).unwrap());
    assert_eq!(s.delayed_triggers.len(), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 603.2c: "whenever you discard one or more cards, you gain that much
/// life" triggers once for cards discarded together, and "that many" counts
/// them, with or without an object pattern on the event.
#[test]
fn one_or_more_discarded_counts_the_cards() {
    for filter in [
        EventFilter::discarded(Who::You),
        EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
    ] {
        let watcher =
            CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
                .with_ability(
                    Ability::triggered(
                        Trigger::OneOrMore(filter),
                        vec![],
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::EventAmount,
                        },
                    )
                    .with_text("Whenever you discard one or more cards, you gain that much life."),
                );
        let s = Scenario::new()
            .permanent(P0, watcher)
            .hand(P0, &[FOREST, ISLAND, FORGET])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FORGET,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), 1, "one trigger for both cards");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 22);
    }
}

/// Rule 603.10a: a creature with "whenever another creature you control
/// dies" that dies at the same time as others looks back in time and sees
/// each of them die, whichever of them the engine moves first.
#[test]
fn a_leaves_the_battlefield_ability_sees_permanents_leaving_with_it() {
    let watcher = || {
        CardDefinition::creature(OracleId::new("mourner"), "Mourner", "{1}", &["Human"], 1, 1)
            .with_ability(Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_control().other()),
                vec![],
                Effect::gain_life(1),
            ))
    };
    let wrath = || {
        CardDefinition::sorcery(OracleId::new("wrath"), "Wrath", "{0}").spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
    };
    let settle = |s: &GameState| {
        let mut s = s.clone();
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    for watcher_first in [true, false] {
        let mut scenario = Scenario::new();
        if watcher_first {
            scenario = scenario
                .permanent(P0, watcher())
                .battlefield(P0, &[BEAR_CUB]);
        } else {
            scenario = scenario
                .battlefield(P0, &[BEAR_CUB])
                .permanent(P0, watcher());
        }
        let s = scenario
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .card_in_hand(P0, wrath())
            .build();
        let life = s.player(P0).life;
        let card = s.find_in_hand(P0, &OracleId::new("wrath")).unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.stack.len(), 2, "once for each other creature of P0's");
        assert_eq!(settle(&s).player(P0).life, life + 2);
    }
}

/// Rules 603.6c / 603.10a: "whenever this creature or another creature
/// you control with flying dies" triggers on the creature's own death
/// whatever it looked like ("this creature" is one alternative of the
/// pattern), and on another creature's only if it had flying.
#[test]
fn this_or_another_leaves_the_battlefield_ability_triggers_on_its_own_departure() {
    let watcher = CardDefinition::creature(
        OracleId::new("ground watcher"),
        "Ground Watcher",
        "{1}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().you_control().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::creature()
                .you_control()
                .with_keyword(Keyword::Flying),
        ])),
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let watcher = s.find_on_battlefield_named(P0, "Ground Watcher").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "Bear Cub has no flying");
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(watcher)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "its own death");
}

/// An enchantment with "whenever a creature you control enters, return up to
/// one target creature you control [matching `filter`] to its owner's hand".
fn entry_bouncer(filter: ObjectFilter) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("bouncer"), "Entry Bouncer", "{0}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control()),
            vec![TargetSpec::object(filter).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}

/// P0 casts Grizzly Bears (mana value 2) next to Bear Cub (2) and Savannah
/// Lions (1), with `bouncer` on the battlefield; the trigger waits for
/// targets.
fn bears_enter(bouncer: CardDefinition) -> GameState {
    let s = Scenario::new()
        .permanent(P0, bouncer)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    s
}

/// Rules 603.3d / 603.10a: a triggered ability's target restriction that
/// names the triggering object ("with lesser mana value" than the creature
/// that entered) is judged against that object as the ability is put on
/// the stack.
#[test]
fn a_trigger_target_compared_with_the_triggering_object() {
    let lesser = ObjectFilter::creature()
        .you_control()
        .max_mana_value_amount(Amount::Minus(
            Box::new(Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::ManaValue,
            }),
            Box::new(Amount::Fixed(1)),
        ));
    let s = bears_enter(entry_bouncer(lesser));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(cub)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "Bear Cub's mana value isn't lesser");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Rules 603.3d / 115.1: "target creature you control other than that
/// creature": the triggering object can't be chosen, another can.
#[test]
fn a_trigger_target_other_than_the_triggering_object() {
    let other = ObjectFilter::creature()
        .you_control()
        .with(Predicate::Not(Box::new(Predicate::Is(Objects::Triggering))));
    let s = bears_enter(entry_bouncer(other));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "not the creature that entered");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Rules 603.3d / 201.2: "target card with the same name as that spell" in a
/// triggered ability's target requirement names the triggering spell, fixed as
/// the ability is put on the stack.
#[test]
fn rule_603_3d_a_trigger_target_with_the_same_name_as_the_triggering_spell() {
    let echo = CardDefinition::enchantment(OracleId::new("test-echo"), "Test Echo", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Instant)),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .same_name_as(Objects::Triggering),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever you cast an instant spell, return target card with the same name as that spell from your graveyard to your hand."),
        );
    let s = Scenario::new()
        .permanent(P0, echo)
        .hand(P0, &[SHOCK])
        .graveyard(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let old_shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bolt)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "Lightning Bolt isn't named Shock");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(old_shock)]));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// "Return all creature cards from your graveyard to the battlefield."
fn mass_return() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("Mass Return"), "Mass Return", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

/// Rules 603.4 / 603.2c: the intervening "if" of a "whenever one or more
/// ... enter" ability is about the whole group that entered at the same
/// time ("if two or more of them are Elves"), checked as they enter and
/// again as it resolves.
#[test]
fn an_intervening_if_about_the_group_that_triggered_it() {
    let watcher = CardDefinition::enchantment(OracleId::new("Elf Herald"), "Elf Herald", "{0}")
        .with_ability(Ability::triggered_if(
            Trigger::OneOrMore(EventFilter::enters(ObjectFilter::creature().you_control())),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::creature()
                            .subtype("Elf")
                            .among(Objects::named("them")),
                    ),
                    what: Aggregate::Count,
                },
                n: 2,
            },
            vec![],
            Effect::gain_life(1),
        ));
    let entered = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, watcher.clone())
            .graveyard(P0, graveyard)
            .card_in_hand(P0, mass_return())
            .build();
        let card = s.find_in_hand_named(P0, "Mass Return").unwrap();
        resolve_top(&act(&s, GameAction::cast(P0, card).build()))
    };
    // The bear enters first, then the elves: two of them are Elves.
    let s = entered(&[GRIZZLY_BEARS, LLANOWAR_ELVES, LLANOWAR_ELVES]);
    assert_eq!(s.stack.len(), 1, "two Elves among them");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = entered(&[LLANOWAR_ELVES, GRIZZLY_BEARS]);
    assert!(s.stack.is_empty(), "only one Elf among them");
}

/// Rules 603.4 / 113.7a: "When this creature enters, if you cast it" is
/// checked again on resolution against the creature as it last existed: a
/// creature bounced in response was still cast (Iridescent Tiger).
#[test]
fn if_you_cast_it_holds_for_a_creature_that_left_in_response() {
    let s = Scenario::new()
        .hand(P0, &[IRIDESCENT_TIGER, UNSUMMON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRIDESCENT_TIGER,
        vec![],
        Payment::from_pool(),
    ));
    let tiger = s.find_on_battlefield(P0, &IRIDESCENT_TIGER).unwrap();
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(tiger)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &IRIDESCENT_TIGER).is_some());
    let s = resolve_top(&s);
    for color in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(s.player(P0).mana_pool.get(color), 1, "{color:?}");
    }
}

/// Rules 603.12 / 601.2c / 608.2c: "discard any number of cards. When you
/// do, up to that many target creatures each get -1/-1": the reflexive
/// ability's number of targets is the number its parent discarded.
#[test]
fn a_reflexive_trigger_takes_up_to_that_many_targets_of_its_parent() {
    let purge = sorcery(
        "purge",
        vec![],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }
            .named("discarded"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("discarded"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().up_to(Amount::named("discarded"))],
                    effect: Box::new(Effect::Pump {
                        what: Objects::EachTarget,
                        power: Amount::Fixed(-1),
                        toughness: Amount::Fixed(-1),
                    }),
                },
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, purge)
        .hand(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS, SAVANNAH_LIONS])
        .build();
    let creatures: Vec<ObjectId> = s.battlefield.clone();
    let forests: Vec<ObjectId> = s.player(P0).hand.iter().copied().skip(1).take(2).collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("purge"),
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, forests);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let three: Vec<Target> = creatures.iter().map(|c| Target::Object(*c)).collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: three.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only up to two: two cards were discarded"
    );
    let s = resolve_top(&choose_targets(&s, P0, three[..2].to_vec()));
    assert!(s.object(creatures[0]).is_none() && s.object(creatures[1]).is_none());
    assert!(s.object(creatures[2]).is_some(), "the third untouched");
}

/// Rules 603.4 / 603.2: "Whenever you cast a spell, if it's an instant,
/// you gain 1 life. This ability triggers only once each turn.": a spell
/// for which the intervening "if" is false doesn't trigger it, so it hasn't
/// triggered yet this turn and the instant cast after still triggers it;
/// a second instant doesn't.
#[test]
fn an_intervening_if_that_fails_doesnt_use_up_once_each_turn() {
    let card = CardDefinition::enchantment(OracleId::new("test-once-if"), "Test Once If", "{0}")
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell()),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::spell().with_type(CardType::Instant),
                },
                vec![],
                Effect::gain_life(1),
            )
            .triggers_only_once_each_turn(),
        );
    let s = Scenario::new()
        .permanent(P0, card)
        .hand(P0, &[SAVANNAH_LIONS, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(abilities_on_stack(&s), 0, "not an instant");
    let s = advance_until(&s, |s| s.stack.is_empty());
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(abilities_on_stack(&s), 1, "the first instant triggers it");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 21);
    let s = bolt(&s);
    assert_eq!(abilities_on_stack(&s), 0, "only once each turn");
}

/// "Whenever you cast a spell, you gain 1 life. This ability triggers only
/// once."
fn triggers_once() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Test Once"),
        "Test Once",
        "{1}",
        &["Bear"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::gain_life(1),
        )
        .triggers_only_once(),
    )
}

/// Rules 603.2 / 400.7: "this ability triggers only once": it doesn't
/// trigger again for the same object, but the permanent that returns after
/// a zone change is a new object whose ability may trigger again.
#[test]
fn an_ability_that_triggers_only_once() {
    let s = Scenario::new()
        .permanent(P0, triggers_once())
        .hand(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT, CLOUDSHIFT],
        )
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(abilities_on_stack(&s), 1);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 21);
    let s = bolt(&s);
    assert_eq!(abilities_on_stack(&s), 0, "it triggered already");
    let s = advance_until(&s, |s| s.stack.is_empty());
    let creature = s.find_on_battlefield_named(P0, "Test Once").unwrap();
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(creature)],
        Payment::from_pool(),
    );
    assert_eq!(abilities_on_stack(&s), 0);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 21);
    // The returned permanent is a new object (400.7): it triggers again.
    let s = bolt(&s);
    assert_eq!(abilities_on_stack(&s), 1, "a new object");
}

/// "Whenever you tap an untapped creature an opponent controls, you gain 1
/// life" (rules 701.26a, 603.2: the player who tapped it is the controller
/// of the spell or ability whose effect or cost tapped it).
fn tap_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-tap-watcher"), "Tap Watcher", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Tapped)
                        .object(ObjectFilter::creature().opponent_controls())
                        .with(EventPredicate::CauseControlledBy(Who::You)),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text(
                "Whenever you tap an untapped creature an opponent controls, you gain 1 life.",
            ),
        )
}

#[test]
fn tapping_an_opponents_creature_with_your_effect_is_you_tapping_it() {
    let tap = CardDefinition::instant(OracleId::new("test-tap"), "Tap It", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, tap_watcher())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, tap)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Tap It").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);

    let s = resolve_top(&s);

    assert_eq!(s.player(P0).life, 21);
    match s
        .history
        .this_turn
        .iter()
        .find(|e| matches!(e, GameEvent::Tapped { .. }))
    {
        Some(GameEvent::Tapped { cause, .. }) => assert_eq!(*cause, Some(P0)),
        other => panic!("expected a Tapped event, got {other:?}"),
    }
}

#[test]
fn an_opponent_tapping_their_own_creature_isnt_you_tapping_it() {
    // Rule 508.1f: the attacking player taps their attackers.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, tap_watcher())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();

    let s = attack(&s, P1, &[bears], P0);

    assert!(s.object(bears).unwrap().tapped);
    assert!(s.stack.is_empty(), "no trigger");
}

// ----- "At the beginning of that player's next end step" (rule 603.7a) --------

/// Rules 603.7a / 603.7c: "return that card ... at the beginning of that
/// player's next end step", the player its owner fixed as the delayed
/// trigger is created: an opponent's card skips your end step and returns
/// at theirs; your own returns at this turn's end step.
#[test]
fn delayed_trigger_at_that_players_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ETERNAL_WANDERER])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_ETERNAL_WANDERER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, wanderer, "+1: Exile");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wanderer,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "not at its controller's end step");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1, "at the owner's end step");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());

    // Its controller's own card returns at this turn's end step.
    let s = Scenario::new()
        .battlefield(P0, &[THE_ETERNAL_WANDERER, BEAR_CUB])
        .unknown_library(P1, 5)
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_ETERNAL_WANDERER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, wanderer, "+1: Exile");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wanderer,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.turn.number, 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Entering doesn't cause abilities to trigger (rule 603.6a) --------------

/// Rules 603.6a / 101.1: "permanents entering don't cause abilities of
/// permanents your opponents control to trigger" keeps only the opponents'
/// abilities from triggering: their "when this enters" and their
/// "whenever another creature enters" alike, whoever's permanent enters,
/// while its controller's own abilities still trigger (here twice, by
/// Elesh Norn's other ability, 603.2d).
#[test]
fn entering_doesnt_trigger_opponents_abilities_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ELESH_NORN_MOTHER_OF_MACHINES])
        .battlefield(P1, &[SOUL_WARDEN])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRABEN_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.stack.len(),
        2,
        "Thraben Inspector's twice, not Soul Warden's"
    );
    assert!(s.stack.iter().all(|e| e.controller == P0));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELESH_NORN_MOTHER_OF_MACHINES, SOUL_WARDEN])
        .hand(P1, &[THRABEN_INSPECTOR])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &THRABEN_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.stack.len(),
        2,
        "Soul Warden twice; the Inspector's own doesn't trigger"
    );
    assert!(s.stack.iter().all(|e| e.controller == P0));
}

/// Rule 201.5a: a triggered ability an Equipment grants that names the
/// Equipment ("Equipped creature has 'Whenever this creature attacks, you
/// may sacrifice Sunfire Torch. When you do, ...'") means that Equipment:
/// with two such Equipment attached, each trigger offers its own.
#[test]
fn a_granted_trigger_names_the_object_that_granted_it() {
    let torch = |name: &str| {
        CardDefinition::equipment(OracleId::new(format!("test-{name}")), name, "{0}", "{0}")
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::permanent().granting_source(),
                        },
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target()],
                            effect: Box::new(Effect::damage(2, 0)),
                        })),
                        otherwise: None,
                    },
                )),
            }))
    };
    let mut g = Game::from(
        Scenario::new()
            .permanent(P0, torch("Torch A"))
            .permanent(P0, torch("Torch B"))
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    let bear = g.bf(P0, &BEAR_CUB);
    let a = g.s.find_on_battlefield_named(P0, "Torch A").unwrap();
    let b = g.s.find_on_battlefield_named(P0, "Torch B").unwrap();
    for torch in [a, b] {
        g.act(
            GameAction::activate(P0, torch, 0)
                .targets(vec![Target::Object(bear)])
                .build(),
        );
        g.resolve_top();
    }
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[bear], P1);
    assert_eq!(g.s.stack.len(), 2);
    let granters: Vec<Option<ObjectId>> = g.s.stack.iter().map(|e| e.granted_by).collect();
    assert!(granters.contains(&Some(a)) && granters.contains(&Some(b)));
    let top = g.s.stack.last().unwrap().granted_by.unwrap();
    g.resolve_top();
    match &g.s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![top], "only its own Equipment"),
        other => panic!("expected the sacrifice choice, got {other:?}"),
    }
    g.s = choose(&g.s, P0, vec![top]);
    g.s = choose_targets(&g.s, P0, vec![Target::Player(P1)]);
    g.resolve_top();
    assert_eq!(g.s.player(P1).life, 18);
    assert!(g.s.object(top).is_none(), "sacrificed");
    let other = if top == a { b } else { a };
    assert!(g.s.object(other).is_some_and(|o| o.is_on_battlefield()));
}

/// Rules 115.1 / 603.2: "whenever an instant spell you control that
/// targets only a single creature deals damage to that creature": only the
/// damage dealt to the spell's own target counts, not the damage the same
/// spell deals to other creatures, and a spell with a second target (a
/// player) doesn't target only a single creature.
#[test]
fn damage_a_spell_deals_to_its_own_target() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(
                            ObjectFilter::spell()
                                .with_type(CardType::Instant)
                                .you_control()
                                .targets_only(ObjectFilter::creature()),
                        )
                        .object(ObjectFilter::creature())
                        .with(EventPredicate::ObjectIsSourceTarget),
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            )
            .with_text("watch"),
        );
    let scorch = CardDefinition::instant(OracleId::new("test-scorch"), "Test Scorch", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(1),
            },
        ]),
    );
    let fork = CardDefinition::instant(OracleId::new("test-fork"), "Test Fork", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::player(),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, scorch)
        .card_in_hand(P0, fork)
        .battlefield(P1, &[CENTAUR_COURSER, HILL_GIANT])
        .build();
    let courser = s.find_on_battlefield(P1, &CENTAUR_COURSER).unwrap();
    let hand = |name: &str| {
        *s.player(P0)
            .hand
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == name)
            .unwrap()
    };

    let mut scorched = resolve_top(
        &cast_from(
            &s,
            P0,
            hand("Test Scorch"),
            vec![Target::Object(courser)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    while !scorched.stack.is_empty() {
        scorched = resolve_top(&scorched);
    }
    assert_eq!(
        scorched.player(P0).life,
        23,
        "2 and 1 to the target, not the 1 to the other creature"
    );

    let mut forked = resolve_top(
        &cast_from(
            &s,
            P0,
            hand("Test Fork"),
            vec![Target::Object(courser), Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    while !forked.stack.is_empty() {
        forked = resolve_top(&forked);
    }
    assert_eq!(forked.player(P0).life, 20, "it targets a player too");
}

/// "Whenever a creature you control enters, you may gain 3 life. Do this
/// only once each turn." with a sorcery making two creatures at once.
fn once_each_turn_position() -> GameState {
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-once-watcher"),
        "Test Once Watcher",
        "{0}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::gain_life(3),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever a creature you control enters, you may gain 3 life. Do this only once each turn."),
    );
    let soldier = CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let muster = CardDefinition::sorcery(OracleId::new("test-muster-two"), "Test Muster", "{0}")
        .spell(vec![], Effect::create_tokens(soldier, 2));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, muster)
        .build();
    let card = s.find_in_hand_named(P0, "Test Muster").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
}

/// Rule 603.2h: "do this only once each turn": both creatures entering at
/// once trigger it; once the first instance does it, the other resolves
/// with no effect.
#[test]
fn do_this_only_once_each_turn_leaves_a_second_instance_with_no_effect() {
    let s = once_each_turn_position();
    assert_eq!(s.stack.len(), 2, "both triggered");
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "nothing to decide: it was done");
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 603.2h: declining the first instance leaves the action not done,
/// so the second may still do it.
#[test]
fn do_this_only_once_each_turn_after_declining() {
    let s = once_each_turn_position();
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).life, 20);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 113.6k: "When you cast this spell and whenever this creature
/// attacks, ..." is one ability with two trigger events; its cast part
/// works on the stack, its attack part on the battlefield.
#[test]
fn a_trigger_on_casting_this_spell_or_another_event() {
    let card = CardDefinition::creature(
        OracleId::new("test-caster-attacker"),
        "Caster Attacker",
        "{1}",
        &["Construct"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::you_cast_this_spell(),
                Trigger::this_attacks(),
            ]),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("When you cast this spell and whenever this creature attacks, you gain 1 life."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card.clone())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let spell = s.find_in_hand_named(P0, "Caster Attacker").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, spell)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.stack.len(), 2, "triggered from the stack");
    assert_eq!(resolve_top(&s).player(P0).life, 21);

    let s = Scenario::new().permanent(P0, card).build();
    let attacker = s.find_on_battlefield_named(P0, "Caster Attacker").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[attacker], P1));
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 603.7c: "when this creature leaves the battlefield this turn,
/// sacrifice that creature": a delayed trigger can wait for its own source.
#[test]
fn a_delayed_trigger_waits_for_its_own_source_to_leave() {
    let mount =
        CardDefinition::creature(OracleId::new("test-mount"), "Test Mount", "{U}", &[], 1, 1)
            .with_ability(Ability::activated(
                vec![],
                vec![TargetSpec::creature()],
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::This,
                        to_graveyard: true,
                        to_exile: true,
                        elsewhere: true,
                    },
                    Effect::sacrifice(Objects::Target(0)),
                )
                .this_turn(),
            ));
    let s = Scenario::new()
        .permanent(P0, mount)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mount = s.find_on_battlefield_named(P0, "Test Mount").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let at = vec![Target::Object(cub)];
    let s = resolve_top(&activate(&s, P0, mount, 0, at, Payment::default()).unwrap());
    let s = resolve_top(&bolt_own(&s, mount));
    assert!(s.object(cub).is_some());
    assert!(resolve_top(&s).object(cub).is_none());
}

/// Rules 603.6c / 603.7c: "Sacrifice a creature: create a token. When that
/// token leaves the battlefield, return the sacrificed card to the
/// battlefield": the delayed ability triggers on any zone the token goes to
/// (its owner's hand too), and refers to the objects that paid its
/// creator's cost.
#[test]
fn a_delayed_trigger_on_leaving_for_any_zone_returns_what_paid_the_cost() {
    let token = CardDefinition::creature_token("Husk", &[], &["Spirit"], 1, 1);
    let altar = CardDefinition::artifact(OracleId::new("test-altar"), "Test Altar", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token, 1).named("created"),
                Effect::Delayed {
                    at: DelayedAt::LeavesBattlefield {
                        target: Objects::named("created"),
                        to_graveyard: true,
                        to_exile: true,
                        elsewhere: true,
                    },
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::PaidForCost,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, altar)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            altar,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(cub)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let husk = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Husk")
        .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(husk)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "it left for a hand");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rules 603.12 / 608.2h: a reflexive triggered ability refers to the
/// permanent its parent sacrificed ("you may sacrifice a creature. When you
/// do, ... that creature's power"), as it last existed on the battlefield.
#[test]
fn a_reflexive_trigger_refers_to_the_sacrificed_permanent() {
    let fling = CardDefinition::sorcery(OracleId::new("test-fling"), "Test Fling", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Called(Name::PAID),
                        what: Quantity::Power,
                    },
                }),
            })),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, fling)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .build();
    let fling = s.find_in_hand_named(P0, "Test Fling").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, fling, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() && s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15, "the Bears were 5/5");
}

/// Rule 603.7c: a delayed triggered ability refers to every object the
/// instruction before it created ("exile it at the beginning of the next
/// end step"): Mimic Vat's copy, doubled by Doubling Season, is exiled
/// twice over.
#[test]
fn a_delayed_trigger_refers_to_every_object_created() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[MIMIC_VAT, DOUBLING_SEASON])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    let vat = s.find_on_battlefield(P0, &MIMIC_VAT).unwrap();
    let ix = ability_index(&s, vat, "Create a token");
    let s = resolve_top(&activate(&s, P0, vat, ix, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.find_all_on_battlefield(P0, &SAVANNAH_LIONS).len(), 2);
    let s = through_end_step(&s);
    assert!(s.find_all_on_battlefield(P0, &SAVANNAH_LIONS).is_empty());
}

/// Rules 603.10a / 115.7: "whenever you cast a spell that targets a
/// creature, those creatures ..." refers to the creatures the spell
/// targeted as it was cast, even after its target is changed.
#[test]
fn a_cast_trigger_remembers_the_targets_the_spell_was_cast_with() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().targeting(ObjectFilter::creature()),
                ),
                vec![],
                Effect::Tap(Objects::Matching(
                    ObjectFilter::creature().targeted_by(Objects::Triggering),
                )),
            )
            .with_text("Whenever you cast a spell that targets a creature, tap those creatures."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, DEFLECTION])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFLECTION,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack[0].targets, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(
        s.object(cub).unwrap().tapped,
        "the creature targeted on cast"
    );
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Dying doesn't cause abilities to trigger (rule 700.4) ------------------

/// "Creatures dying don't cause abilities to trigger" on a permanent of this
/// kind.
fn hush(name: &str, creature: bool) -> CardDefinition {
    let st = Ability::Static(StaticAbility::dying_doesnt_trigger(ObjectFilter::creature()));
    if creature {
        CardDefinition::creature(OracleId::new(name), name, "{1}", &[], 1, 2).with_ability(st)
    } else {
        CardDefinition::enchantment(OracleId::new(name), name, "{1}").with_ability(st)
    }
}

/// An enchantment with "whenever another creature dies, you gain 1 life"
/// and "whenever a creature card is put into a graveyard from anywhere, you
/// gain 10 life".
fn mourner() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("mourner"), "Mourner", "{1}")
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::creature(), FilterZone::Any),
            vec![],
            Effect::gain_life(10),
        ))
}

/// A 2/2 with "when this dies, you gain 100 life" and "when this is put
/// into a graveyard from anywhere, you gain 1000 life".
fn self_mourner() -> CardDefinition {
    CardDefinition::creature(OracleId::new("selfm"), "Self Mourner", "{1}", &[], 2, 2)
        .with_ability(Ability::when_dies(Effect::gain_life(100)))
        .with_ability(Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::gain_life(1000),
        ))
}

fn wrath(s: &GameState) -> GameState {
    advance_until(
        &cast(s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()),
        |s| s.stack.is_empty(),
    )
}

/// Rules 700.4 / 101.1 (Hushbringer's rulings): with the static's source
/// staying on the battlefield, creatures dying cause no dies trigger (their
/// own or another permanent's) and no other permanent's "put into a
/// graveyard from anywhere" trigger, but the dying card's own "from
/// anywhere" trigger still triggers.
#[test]
fn dying_doesnt_trigger_while_its_source_stays() {
    let s = Scenario::new()
        .permanent(P0, hush("Hush", false))
        .permanent(P0, mourner())
        .permanent(P0, self_mourner())
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = wrath(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(
        s.player(P0).life,
        1020,
        "only the dying card's own from-anywhere trigger"
    );
}

/// Hushbringer's rulings: a creature dying at the same time as the static's
/// source (the source itself included) doesn't cause leaves-the-battlefield
/// abilities to trigger (they look back, 603.10a), but "from anywhere"
/// abilities, which don't look back, trigger once the source is gone.
#[test]
fn dying_with_its_source_stops_only_abilities_that_look_back() {
    // Whichever of them is destroyed first (rule 603.2c: the triggers are
    // checked once the whole event is over).
    for hush_first in [true, false] {
        let mut s = Scenario::new();
        if hush_first {
            s = s.permanent(P0, hush("Hush", true));
        }
        s = s.permanent(P0, mourner()).permanent(P0, self_mourner());
        if !hush_first {
            s = s.permanent(P0, hush("Hush", true));
        }
        let s = s
            .hand(P0, &[WRATH_OF_GOD])
            .mana(P0, ManaType::White, 4)
            .build();
        let s = wrath(&s);
        assert_eq!(
            s.player(P0).life,
            20 + 2 * 10 + 1000,
            "two creature cards put into a graveyard, and the Self Mourner's own; no dies trigger"
        );
    }
}

/// Rule 700.4 / Hushbringer's rulings: a noncreature permanent going to the
/// graveyard isn't a creature dying; a sacrifice is its own event and
/// still triggers ("whenever you sacrifice a creature").
#[test]
fn dying_doesnt_trigger_leaves_other_events_alone() {
    let watcher = CardDefinition::enchantment(OracleId::new("sacw"), "Sac Watcher", "{1}")
        .with_ability(Ability::triggered(
            Trigger::sacrificed(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(10),
        ));
    let s = Scenario::new()
        .permanent(P0, hush("Hush", false))
        .permanent(P0, watcher)
        .battlefield(P0, &[VISCERA_SEER, BEAR_CUB])
        .library(P0, &[FOREST, SWAMP])
        .build();
    let seer = s.find_on_battlefield(P0, &VISCERA_SEER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        seer,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(
        abilities_on_stack(&s),
        2,
        "the Seer's ability and the sacrifice trigger, not the dies one"
    );
}

/// Rules 603.2c / 701.9a: "when this creature dies or when you discard it"
/// is one ability with two trigger events: the discard half triggers from
/// the graveyard the card was discarded to, like a whole "when you discard
/// this card" ability, and the dies half as usual.
#[test]
fn a_dies_or_discard_trigger_triggers_on_either() {
    let cow = CardDefinition::creature(OracleId::new("cow"), "Test Cow", "{0}", &[], 2, 2)
        .with_ability(Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_dies(), Trigger::DiscardThis]),
            vec![],
            Effect::gain_life(5),
        ));
    let s = Scenario::new()
        .permanent(P0, discarder())
        .card_in_hand(P0, cow.clone())
        .build();
    let card = s.player(P0).hand[0];
    let s = advance_until(&discard_for_life(&s, card), |s| s.stack.is_empty());
    assert_eq!(
        s.player(P0).life,
        26,
        "1 for the discard ability, 5 for the cow"
    );

    let s = Scenario::new()
        .permanent(P0, cow)
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = wrath(&s);
    assert_eq!(s.player(P0).life, 25, "the dies half");
}

/// Rules 601.2h / 603.4: a spell's own cast trigger sees the cost paid to
/// cast it ("when you do, copy this spell for each creature sacrificed this
/// way"): the sacrificed creatures are `Objects::PaidForCost` to its
/// intervening "if" and its effect.
#[test]
fn a_spells_cast_trigger_sees_what_was_sacrificed_to_cast_it() {
    let sacrificed = || Amount::Aggregate {
        over: Objects::PaidForCost,
        what: Aggregate::Count,
    };
    let spell = CardDefinition::instant(OracleId::new("test-plumb"), "Test Plumb", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            ObjectFilter::creature().you_control(),
            0,
        )))
        .with_ability(Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            Condition::AmountAtLeast {
                amount: sacrificed(),
                n: 1,
            },
            vec![],
            Effect::copy_spell(Objects::Triggering).times(sacrificed()),
        ))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Plumb").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let sacrificing = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let two = cast_from(&s, P0, card, vec![], sacrificing(&[cub, lions])).unwrap();
    assert_eq!(two.stack.len(), 2, "the trigger");
    let two = advance_until(&two, |s| s.stack.is_empty());
    assert_eq!(two.player(P0).life, 23, "the spell and two copies");
    // Nothing sacrificed: no trigger.
    let none = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(none.stack.len(), 1);
}

/// Rules 603.3d / 608.2h: a triggered ability's target "with mana value X
/// or less, where X is the amount of damage this creature dealt" reads the
/// event's amount as the ability is put on the stack.
#[test]
fn a_trigger_target_filter_reads_the_event_amount() {
    let singer = CardDefinition::creature(
        OracleId::new("test-singer"),
        "Test Singer",
        "{0}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature)
                .max_mana_value_amount(Amount::EventAmount),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    ));
    let s = Scenario::new()
        .permanent(P0, singer)
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let singer = s.find_on_battlefield_named(P0, "Test Singer").unwrap();
    let s = attack(&s, P0, &[singer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5 is more than 3"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 113.7a / 115.1 / 603.2: "Whenever another creature becomes the
/// target of an ability of a land you control named [X]": the targeting
/// ability's source is judged, not the ability itself.
#[test]
fn becoming_the_target_of_an_ability_of_a_source_matching_a_filter() {
    let maze = |name: &str| {
        CardDefinition::land(OracleId::new(format!("test-{name}")), name).with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 0),
            )
            .with_text("{T}: Target creature gets +1/+0 until end of turn."),
        )
    };
    let warden = CardDefinition::creature(OracleId::new("test-warden"), "Test Warden", "{0}", &["Minotaur"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::creature().other())
                        .with(EventPredicate::AbilitySource(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control()
                                .named("Test Maze"),
                        )),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever another creature becomes the target of an ability of a land you control named Test Maze, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, warden)
        .permanent(P0, maze("Test Maze"))
        .permanent(P0, maze("Test Other"))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let life = s.player(P0).life;
    let the_maze = s.find_on_battlefield_named(P0, "Test Maze").unwrap();
    let other = s.find_on_battlefield_named(P0, "Test Other").unwrap();
    // Another land's ability: no trigger.
    let s2 = activate(
        &s,
        P0,
        other,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s2.stack.len(), 1);
    // The named land's ability: it triggers.
    let s = activate(
        &s,
        P0,
        the_maze,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the trigger is on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 1);
}

/// Rule 603.2c: "whenever you discard one or more cards for the first time
/// each turn, draw that many": the whole first group counts; a later
/// group doesn't trigger.
#[test]
fn one_or_more_for_the_first_time_each_turn_is_the_first_group() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-sage"), "Test Sage", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any))
                    .with(EventPredicate::FirstGroupThisTurn),
            ),
            vec![],
            Effect::GainLife { player: PlayerRef::Controller, amount: Amount::EventAmount },
        )
        .with_text("Whenever you discard one or more cards for the first time each turn, you gain that much life."),
    );
    let discard = |n: i32, name: &str| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").spell(
            vec![],
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(n)),
            },
        )
    };
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, discard(2, "Test Two"))
        .card_in_hand(P0, discard(1, "Test One"))
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let life = s.player(P0).life;
    let card = s.find_in_hand_named(P0, "Test Two").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    if s.pending.is_some() {
        let two: Vec<ObjectId> = s
            .player(P0)
            .hand
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == "Forest")
            .take(2)
            .collect();
        s = choose(&s, P0, two);
    }
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 2);
    let card = s.find_in_hand_named(P0, "Test One").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    if s.pending.is_some() {
        let one = s.player(P0).hand[0];
        s = choose(&s, P0, vec![one]);
    }
    assert!(s.stack.is_empty(), "not the first time this turn");
}

/// Rules 603.7b / 603.2c: a delayed "whenever one or more creatures you
/// control deal combat damage to a player this turn" triggers once for the
/// simultaneous damage of two attackers, not once per creature; two such
/// delayed abilities (the spell cast twice) trigger once each.
#[test]
fn rule_603_7b_a_delayed_one_or_more_trigger_triggers_once_per_batch() {
    let rally = || {
        CardDefinition::instant(OracleId::new("test-rally"), "Test Rally", "{0}").spell(
            vec![],
            Effect::Delayed {
                at: DelayedAt::WheneverThisTurn(Box::new(Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(ObjectFilter::creature().you_control()),
                ))),
                effect: Box::new(Effect::gain_life(1)),
                targets: vec![],
                this_turn: true,
            },
        )
    };
    for casts in [1usize, 2] {
        let mut sc = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS]);
        for _ in 0..casts {
            sc = sc.card_in_hand(P0, rally());
        }
        let mut s = sc.build();
        for _ in 0..casts {
            let card = s.find_in_hand_named(P0, "Test Rally").unwrap();
            s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        }
        let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &bears, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        assert_eq!(s.player(P1).life, 16);
        assert_eq!(s.stack.len(), casts, "one trigger per delayed ability");
    }
}

/// Rules 603.7e / 603.10a: a delayed "when this creature dies this turn"
/// created by the creature's own ability refers to that creature (the
/// delayed ability's source) and, looking back, triggers as it dies.
#[test]
fn rule_603_7e_a_delayed_trigger_on_its_own_source_dying() {
    let guardian = CardDefinition::creature(
        OracleId::new("test-guardian"),
        "Test Guardian",
        "{0}",
        &["Golem"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(ObjectFilter::attached_self()))),
                Effect::gain_life(3),
            )
            .this_turn(),
        )
        .with_text("When this creature dies this turn, you gain 3 life."),
    );
    let s = Scenario::new()
        .permanent(P0, guardian)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Guardian").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    // Another creature dying doesn't trigger it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "it died: the delayed trigger");
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Rules 113.6b / 603.4: "at the beginning of your upkeep, if this card is
/// exiled with an egg counter on it, remove an egg counter from it. Then if
/// this card has no egg counters on it, return it to the battlefield": the
/// ability functions in exile (its owner controls it), and not on the
/// battlefield; with no egg counter it doesn't trigger.
#[test]
fn rule_113_6b_a_triggered_ability_that_functions_in_exile() {
    let egg = || CounterKind::Named("egg".to_string());
    let hatchling = CardDefinition::creature(
        OracleId::new("test-egg-dragon"),
        "Test Egg Dragon",
        "{0}",
        &["Dragon"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_in_exile(
            Trigger::step_begins(Step::Upkeep, Who::You),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::in_zone(FilterZone::Exile).with_counter(egg()),
            }),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: egg(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::in_zone(FilterZone::Exile)
                            .with(Predicate::Not(Box::new(Predicate::AnyCounter))),
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, if this card is exiled with an egg counter on it, remove an egg counter from it. Then if this card has no egg counters on it, return it to the battlefield."),
    );
    let upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0 && s.priority.is_some()
        })
    };
    // Two egg counters: one comes off, it stays; the next upkeep it returns.
    let s = Scenario::new()
        .card_in_exile(P0, hatchling.clone())
        .counters(P0, &OracleId::new("test-egg-dragon"), egg(), 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = upkeep(&s);
    assert_eq!(s.stack.len(), 1, "it triggers from exile");
    let s = resolve_top(&s);
    let card = s.exile[0];
    assert_eq!(s.object(card).unwrap().counter(&egg()), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = upkeep(&act(&s, GameAction::pass(P1)));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Test Egg Dragon").is_some(),
        "hatched"
    );
    // On the battlefield it doesn't trigger.
    let s = act(&s, GameAction::pass(P0));
    let s = upkeep(&act(&s, GameAction::pass(P1)));
    assert!(s.stack.is_empty());
    // No egg counter in exile: no trigger.
    let s = Scenario::new()
        .card_in_exile(P0, hatchling)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = upkeep(&s);
    assert!(s.stack.is_empty());
}

/// Rules 603.7a, 508.4: "Whenever this creature attacks, exile it. Return
/// it to the battlefield under your control tapped and attacking at the
/// beginning of the declare attackers step on your next turn" (Meandering
/// Towershell): not at the opponent's declare attackers step, but at yours
/// on your next turn, after attackers are declared (508.2b); it's
/// attacking without having been declared.
#[test]
fn rule_603_7a_a_delayed_trigger_at_a_step_of_your_next_turn() {
    let turtle = CardDefinition::creature(
        OracleId::new("test-towershell"),
        "Test Towershell",
        "{3}{G}{G}",
        &["Turtle"],
        5,
        9,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::delayed(
                    DelayedAt::StepOfYourNextTurn(Step::DeclareAttackers),
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: false,
                            tapped: true,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }
                        .named("entered"),
                        Effect::PutIntoCombatAttacking(Objects::named("entered")),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, exile it."),
    );
    let s = Scenario::new()
        .permanent(P0, turtle)
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Towershell").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[id], P1));
    assert!(s.find_on_battlefield_named(P0, "Test Towershell").is_none());
    assert_eq!(s.delayed_triggers.len(), 1);
    let turn = s.turn.number;
    // The opponent's turn: their declare attackers step doesn't return it.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(s.find_on_battlefield_named(P0, "Test Towershell").is_none());
    let s = attack(&s, P0, &[], P1);
    assert_eq!(
        s.stack.len(),
        1,
        "it triggers at the declare attackers step"
    );
    let s = resolve_top(&s);
    let back = s.find_on_battlefield_named(P0, "Test Towershell").unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert!(s.object(back).unwrap().is_attacking());
    let life = s.player(P1).life;
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, life - 5);
}

/// "[Effect], then at the beginning of your next upkeep, it deals 3 damage
/// to target player unless that player pays {1} before that step."
fn quench() -> CardDefinition {
    sorcery(
        "test-quench-later",
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::Upkeep, Who::You))),
                Effect::damage(3, 0),
            )
            .unless_paid_before(PlayerRef::Target(0), ManaCost::parse("{1}").unwrap()),
        ]),
    )
}

/// Rules 116.2c / 603.7: "[later] unless [player] pays [cost] before that
/// step": until the delayed triggered ability triggers, that player may
/// pay the cost as a special action (any time they have priority, no
/// stack) to stop it; unpaid, it triggers as usual and the action is gone.
#[test]
fn rule_116_2c_paying_to_stop_a_delayed_trigger() {
    let s = Scenario::new()
        .card_in_hand(P0, quench())
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-quench-later"),
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.delayed_triggers.len(), 1);
    // Only the player who may pay is offered it.
    assert!(queries::special_actions(&s, P0).is_empty());
    let offered = queries::special_actions(&s, P1);
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].cost, "{1}");
    assert!(!offered[0].label.is_empty());

    // Unpaid: it triggers at P0's next upkeep, and the action is gone.
    let unpaid = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert!(queries::special_actions(&unpaid, P1).is_empty());
    let unpaid = resolve_top(&unpaid);
    assert_eq!(unpaid.player(P1).life, 14);

    // Paid on P1's own turn (any time they have priority): it never
    // triggers.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P1));
    let index = queries::special_actions(&s, P1)[0].index;
    let s = apply(
        &s,
        GameAction::TakeSpecialAction {
            player: P1,
            index,
            payment: Payment::tap(&[island]),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.stack.is_empty(), "a special action: no stack");
    assert!(s.delayed_triggers.is_empty());
    assert!(queries::special_actions(&s, P1).is_empty());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 603.7b / 611.2b: "{T}: For as long as this artifact remains
/// tapped, at the beginning of each end step, you gain 1 life": a delayed
/// triggered ability that triggers each time until its duration ends, and
/// is gone once it has (here, as the artifact untaps).
#[test]
fn rule_603_7b_a_delayed_whenever_for_as_long_as() {
    let lamp = CardDefinition::artifact(OracleId::new("test-lamp"), "Test Lamp", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::delayed(
                    DelayedAt::whenever_for_as_long_as(
                        Trigger::step_begins(Step::End, Who::Any),
                        ForAsLongAs::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::permanent().tapped(true),
                        },
                    ),
                    Effect::gain_life(1),
                ),
            )
            .with_text("{T}: For as long as this artifact remains tapped, at the beginning of each end step, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, lamp)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s
        .find_on_battlefield(P0, &OracleId::new("test-lamp"))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // P1's end step: still tapped, it triggers again.
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!((s.turn.number, s.turn.step), (2, Step::End));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    // P0's untap step untaps it: the duration is over.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.delayed_triggers.is_empty());
}

/// Rule 603.6a: cards a player chooses to put onto the battlefield together
/// (Collected Company) enter at the same time: each sees the other, in
/// whichever order they were chosen.
#[test]
fn chosen_cards_put_onto_the_battlefield_enter_together() {
    let company = CardDefinition::sorcery(OracleId::new("test-company"), "Company", "{0}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Creature),
            2,
            mtg_engine::effect::CardDestination::Battlefield,
        ),
    );
    for warden_first in [true, false] {
        let s = Scenario::new()
            .card_in_hand(P0, company.clone())
            .library(P0, &[SOUL_WARDEN, GRIZZLY_BEARS])
            .build();
        let card = s.player(P0).hand[0];
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let mut chosen = vec![
            find_in_library(&s, P0, &SOUL_WARDEN).unwrap(),
            find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap(),
        ];
        if !warden_first {
            chosen.reverse();
        }
        let s = resolve_stack(&choose(&s, P0, chosen));
        assert_eq!(s.player(P0).life, 21, "warden first: {warden_first}");
    }
}

/// Rules 302.2 / 116.2a / 608.2c: "whenever a player puts a permanent onto
/// the battlefield": the player whose instruction or spell puts it there,
/// whoever controls it; with "each player returns ...", each puts their own;
/// a creature entering under another player's control by a replacement was
/// still put there by the first; a created token was put by nobody.
#[test]
fn rule_608_2c_who_puts_a_permanent_onto_the_battlefield() {
    let toll = || {
        CardDefinition::enchantment(OracleId::new("test-toll"), "Toll", "{0}").with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::puts_onto_battlefield(
                    Who::Any,
                    ObjectFilter::creature(),
                )),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a player puts a creature onto the battlefield, they lose 1 life."),
        )
    };
    let under_owners = |what: ObjectFilter| Effect::PutOntoBattlefield {
        what: Objects::Matching(what),
        owner_controls: true,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    let creatures = || {
        ObjectFilter::card_in_graveyard()
            .for_any_player()
            .with_type(CardType::Creature)
    };
    let bear = CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2);
    for (what, effect, lost) in [
        ("you put", under_owners(creatures()), (2, 0)),
        (
            "each player puts",
            Effect::performed_by(PlayerRef::EachPlayer, under_owners(creatures())),
            (1, 1),
        ),
        (
            "an opponent puts",
            Effect::performed_by(PlayerRef::EachOpponent, under_owners(creatures())),
            (0, 2),
        ),
        ("a token", Effect::create_tokens(bear, 1), (0, 0)),
    ] {
        let s = Scenario::new()
            .permanent(P0, toll())
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[SAVANNAH_LIONS])
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("test-return"), "Return", "{0}")
                    .spell(vec![], effect),
            )
            .build();
        let card = s.find_in_hand_named(P0, "Return").unwrap();
        let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(
            (20 - s.player(P0).life, 20 - s.player(P1).life),
            lost,
            "{what}"
        );
    }
    // A creature spell: its controller (302.2).
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, toll())
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Rules 115.6 / 608.2b: "up to one target" left unchosen: the ability has
/// no target to be illegal, so it resolves and does the rest.
#[test]
fn rule_115_6_a_trigger_with_its_optional_target_unchosen_resolves() {
    let cheerer = CardDefinition::creature(
        OracleId::new("test-cheerer"),
        "Cheerer",
        "{0}",
        &["Beast"],
        3,
        5,
    )
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::object(ObjectFilter::creature().you_control()).optional()],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, cheerer)
        .build();
    let cheerer = s.find_on_battlefield_named(P0, "Cheerer").unwrap();
    let s = attack(&s, P0, &[cheerer], P1);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// Rules 201.5a / 601.2a: "until end of turn, permanents your opponents
/// control gain 'When this permanent deals damage to the player who cast
/// [this spell], ...'": the player who cast the spell that granted it, no
/// other; and no one for a copy of it that wasn't cast.
#[test]
fn a_granted_trigger_names_the_player_who_cast_the_spell() {
    let rebuke = CardDefinition::instant(OracleId::new("test-rebuke"), "Test Rebuke", "{0}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(ObjectFilter::permanent().opponent_controls()),
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached_self())
                        .with(EventPredicate::PlayerIs(PlayerRef::CasterOfGranter)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(2),
                    },
                ]),
            ),
        ),
    );
    let echo = CardDefinition::instant(OracleId::new("test-echo"), "Test Echo", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(0),
    );
    let pinger =
        CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}").with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(1, 0)),
        );
    let s = Scenario::new()
        .permanent(P1, pinger)
        .card_in_hand(P0, rebuke)
        .card_in_hand(P0, echo)
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    let hand = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    let rebuke = hand(&s, "Test Rebuke");
    let s = cast_from(&s, P0, rebuke, vec![], Payment::default()).unwrap();
    let spell = Target::Object(s.stack[0].source_object());
    let echo = hand(&s, "Test Echo");
    let copied = cast_from(&s, P0, echo, vec![spell], Payment::default()).unwrap();
    // The original and the copy have both resolved.
    let copied = resolve_top(&resolve_top(&resolve_top(&copied)));
    assert!(copied.stack.is_empty());
    for s in [resolve_top(&s), copied] {
        let ping = |at: PlayerId| {
            let s = act(&s, GameAction::pass(P0));
            let at = vec![Target::Player(at)];
            resolve_top(&activate(&s, P1, pinger, 0, at, Payment::default()).unwrap())
        };
        assert!(ping(P1).stack.is_empty());
        let s = ping(P0);
        assert_eq!(s.stack.len(), 1, "once, for the spell that was cast");
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield_named(P1, "Test Pinger").is_none());
        assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
    }
}

/// Rule 603.7c: "when [each of those creatures] dies this turn": each of the
/// delayed abilities a "for each" makes waits for its own creature.
#[test]
fn rule_603_7c_a_delayed_trigger_for_each_object_waits_for_that_object() {
    let instant = |name: &str, targets, effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
    };
    let watch = Effect::ForEachObject {
        what: Objects::EachTarget,
        effect: Box::new(
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Affected,
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::gain_life(1),
            )
            .this_turn(),
        ),
    };
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT, SAVANNAH_LIONS])
        .card_in_hand(
            P0,
            instant(
                "Watch",
                vec![TargetSpec::creature(), TargetSpec::creature()],
                watch,
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Kill",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let [bear, giant] =
        [BEAR_CUB, HILL_GIANT].map(|c| Target::Object(s.find_on_battlefield(P1, &c).unwrap()));
    let play = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_stack(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
    };
    let s = play(&s, "Watch", vec![bear, giant]);
    let s = play(&s, "Kill", vec![]);
    assert_eq!(
        s.player(P0).life,
        22,
        "one for each of the two, none for the third"
    );
}

/// Rule 603.7c: "at the beginning of its owner's next upkeep" waits for the
/// owner of the object that made it, though that object is gone by then.
#[test]
fn rule_603_7c_a_delayed_trigger_waits_for_its_sources_owner() {
    let traveler = CardDefinition::artifact(OracleId::new("test-traveler"), "Traveler", "{1}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins_of(
                        Step::Upkeep,
                        PlayerRef::OwnerOfThis,
                    ))),
                    Effect::gain_life(1),
                ),
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, traveler)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_on_battlefield_named(P0, "Traveler").unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!((s.turn.number, s.turn.active_player), (3, P0));
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 603.7b / 611.2a / 514.2: "until the end of [that player]'s next
/// turn, whenever they cast a spell, ...": the player is fixed as it's
/// created; it triggers each time, this turn too, through that turn, whatever
/// turns come between, and is gone as that turn's cleanup ends.
#[test]
fn rule_603_7b_until_the_end_of_another_players_next_turn() {
    let curse = |lasts: ForAsLongAs| {
        CardDefinition::instant(OracleId::new("test-curse"), "Curse", "{0}").spell(
            vec![TargetSpec::player()],
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::delayed(
                    DelayedAt::whenever_for_as_long_as(
                        Trigger::On(
                            EventFilter::cast(Who::Any, ObjectFilter::spell())
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        ),
                        lasts,
                    ),
                    Effect::rad_counters(PlayerRef::Triggering, 1),
                )),
            },
        )
    };
    let blank = || {
        CardDefinition::instant(OracleId::new("test-blank"), "Blank", "{0}")
            .spell(vec![], Effect::gain_life(1))
    };
    let mut b = Scenario::new()
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .card_in_hand(
            P0,
            curse(ForAsLongAs::UntilTheEndOfNextTurnOf(PlayerRef::ThatPlayer)),
        );
    for p in [P0, P1] {
        for _ in 0..4 {
            b = b.card_in_hand(p, blank());
        }
    }
    let s = b.clone().build();
    let cast_blank = |s: &GameState, p: PlayerId| {
        let card = s.find_in_hand_named(p, "Blank").unwrap();
        let s = if s.priority == Some(p) {
            s.clone()
        } else {
            act(s, GameAction::pass(s.priority.unwrap()))
        };
        resolve_stack(&cast_from(&s, p, card, vec![], Payment::default()).unwrap())
    };
    let rad = |s: &GameState, p: PlayerId| s.player(p).counter(&CounterKind::rad());
    let card = s.find_in_hand_named(P0, "Curse").unwrap();
    let cursed = resolve_stack(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    let words = queries::effects_view(&cursed, Some(P0));
    let words = serde_json::to_string(&words).unwrap();
    assert!(
        words.contains("until the end of your opponent's next turn"),
        "{words}"
    );
    // This turn: whoever casts, only P1 gets one.
    let s = cast_blank(&cast_blank(&cursed, P0), P1);
    assert_eq!((rad(&s, P0), rad(&s, P1)), (0, 1));
    // P1's next turn, to its end.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End && s.priority.is_some()
    });
    let before = rad(&s, P1);
    let s = cast_blank(&s, P1);
    assert_eq!(rad(&s, P1), before + 1);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority == Some(P0));
    assert!(s.delayed_triggers.is_empty());
    let before = rad(&s, P1);
    assert_eq!(rad(&cast_blank(&s, P1), P1), before);

    // An extra turn for P0 comes first: still P1's next turn.
    let mut s = cursed.clone();
    s.turn.extra_turns.push(mtg_engine::turn::ExtraTurn {
        player: P0,
        rules: vec![],
        id: 1,
    });
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority == Some(P1));
    assert_eq!(s.turn.active_player, P1);
    let before = rad(&s, P1);
    assert_eq!(rad(&cast_blank(&s, P1), P1), before + 1);
}

/// Rules 603.2d / 510.2 / 120.4d: "if a creature you control dealing combat
/// damage to a player causes a triggered ability of a permanent you control
/// to trigger, that ability triggers an additional time": also an ability
/// that triggers on all the damage a creature dealt, or all a player was
/// dealt, at once.
#[test]
fn damage_that_causes_a_trigger_on_the_total_dealt() {
    let felix = doubles_damage_triggers(
        EventFilter::player_dealt_damage(Who::Any, Some(true))
            .source(ObjectFilter::creature().you_control()),
    );
    let struck = CardDefinition::enchantment(OracleId::new("test-struck"), "Struck", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .by(Who::Opponent)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, felix)
        .permanent(P0, struck)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPIRIT_LINK, P0, &GRIZZLY_BEARS)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.stack.len(), 4, "both abilities, twice each");
    let life = s.player(P0).life;
    assert_eq!(resolve_stack(&s).player(P0).life, life + 2 * 2 + 2);
}

fn doubles_damage_triggers(cause: EventFilter) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-again"), "Test Again", "{0}").with_ability(
        Ability::Static(StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::permanent().you_control(),
            cause: Some(cause),
        }),
    )
}

/// Rules 603.2d / 120.4d: "if a creature you control being dealt damage
/// causes ...": only for the creature's own damage, not what the same
/// source dealt a player at the same time, and once however many abilities
/// watch.
#[test]
fn a_creature_dealt_damage_causes_triggers_on_the_total() {
    let wayta = doubles_damage_triggers(
        EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::creature().you_control()),
    );
    let hurt = CardDefinition::creature(OracleId::new("test-hurt"), "Hurt", "{0}", &[], 2, 4)
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, wayta)
        .permanent(P0, hurt)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hurt = s.find_on_battlefield_named(P0, "Hurt").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hurt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2);
}

/// Rules 603.2c / 603.2d: a "whenever one or more creatures you control deal
/// combat damage" ability triggers once for the step's damage, and as many
/// more times as the part of it with the most causes, whichever part comes
/// first.
#[test]
fn a_one_or_more_ability_triggers_again_for_a_later_part_of_the_event() {
    let horn = CardDefinition::artifact(OracleId::new("test-horn"), "Horn", "{1}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::creature().you_control())
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::gain_life(1),
        ),
    );
    let felix = doubles_damage_triggers(
        EventFilter::player_dealt_damage(Who::Any, Some(true))
            .source(ObjectFilter::creature().you_control()),
    );
    let s = Scenario::new()
        .permanent(P0, felix)
        .permanent(P0, horn)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P1, test_jace())
        .build();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let [bears, giant] = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    for (at_jace, at_player) in [(bears, giant), (giant, bears)] {
        let attack = |attacker, target| AttackDeclaration { attacker, target };
        let s = act(
            &to_declare_attackers(&s),
            GameAction::declare_attackers(
                P0,
                vec![
                    attack(at_jace, AttackTarget::Planeswalker(jace)),
                    attack(at_player, AttackTarget::Player(P1)),
                ],
            )
            .build(),
        );
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        assert_eq!(s.stack.len(), 2);
        assert_eq!(resolve_stack(&s).player(P0).life, 22);
    }
}

/// Rules 601.2c / 603.3d: "up to X target creatures" with X 0 has no target
/// to choose, so nobody is asked: the ability goes on the stack without one.
#[test]
fn up_to_zero_targets_asks_nothing() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::scries(Who::You),
            vec![TargetSpec::creature().up_to(Amount::EventAmount)],
            Effect::Tap(Objects::EachTarget),
        ));
    let look = CardDefinition::instant(OracleId::new("test-look"), "Look", "{0}")
        .spell(vec![], Effect::scry(1));
    for library in [0, 1] {
        let s = Scenario::new()
            .permanent(P0, watcher.clone())
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P0, look.clone())
            .unknown_library(P0, library)
            .build();
        let id = s.find_in_hand_named(P0, "Look").unwrap();
        let mut s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
        if library == 1 {
            assert!(s.pending.is_some(), "what to do with the card");
            s = choose(&s, P0, vec![]);
        }
        let asked = matches!(s.pending, Some(Decision::TriggerTargets { .. }));
        assert_eq!(asked, library == 1);
        assert_eq!(s.stack.len(), 1 - library);
    }
}

/// Rules 601.2d / 603.3d: each target of a divided effect gets at least one,
/// so with nothing to divide there is no target to choose and nobody is
/// asked. "Any number of targets" goes on the stack without one; "one or two
/// targets", which needs one, is removed.
#[test]
fn nothing_divided_among_targets_asks_nothing() {
    let core = |spec: fn(TargetSpec) -> TargetSpec| {
        CardDefinition::enchantment(OracleId::new("test-core"), "Core", "{0}").with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![spec(TargetSpec::creature())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            ),
        )
    };
    let gain = CardDefinition::instant(OracleId::new("test-gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let ways: [fn(TargetSpec) -> TargetSpec; 2] = [
        |spec| spec.divided_amount(Amount::age_counters()),
        |spec| spec.divided_among_at_most(Amount::age_counters(), 2),
    ];
    for (needs_one, way) in ways.into_iter().enumerate() {
        for counters in [0, 1] {
            let s = Scenario::new()
                .permanent(P0, core(way))
                .counters(
                    P0,
                    &OracleId::new("test-core"),
                    CounterKind::age(),
                    counters,
                )
                .battlefield(P1, &[BEAR_CUB])
                .card_in_hand(P0, gain.clone())
                .build();
            let id = s.find_in_hand_named(P0, "Gain").unwrap();
            let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
            let asked = matches!(s.pending, Some(Decision::TriggerTargets { .. }));
            assert_eq!(asked, counters == 1);
            let on_stack = usize::from(!asked && needs_one == 0);
            assert_eq!(s.stack.len(), on_stack, "{counters} counters");
        }
    }
}
