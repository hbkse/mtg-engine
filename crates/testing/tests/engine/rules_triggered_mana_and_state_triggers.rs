//! Triggered mana abilities (rules 605.1b, 605.4a) and state triggers
//! (rule 603.8).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

#[test]
fn wild_growth_adds_an_additional_green_without_using_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(s.stack.is_empty(), "rule 605.4a: it resolves immediately");
}

#[test]
fn wild_growth_mana_can_pay_while_casting() {
    // Rule 605.4a: the extra mana is there as soon as the Forest is tapped
    // for mana while paying (605.3a).
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .hand(P0, &[BEAR_CUB])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&[forest]));
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn wild_growth_on_an_opponents_land_gives_the_mana_to_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .attached(P0, &WILD_GROWTH, P1, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = GameState {
        priority: Some(P1),
        ..s
    };
    let s = activate(&s, P1, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rules 603.2 / 605.1b: "whenever you tap a land for mana while [condition]"
/// is a triggered mana ability, whose condition is part of the event.
#[test]
fn rule_106_12a_a_mana_trigger_while_a_condition_holds() {
    let regalia = CardDefinition::artifact(OracleId::new("test-regalia"), "Regalia", "{0}")
        .with_ability(Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::TappedForMana(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
                condition: Condition::you_are_the_monarch(),
            },
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Red, ManaType::Blue],
                count: 1,
            }),
        ));
    for (monarch, total) in [(P0, 2), (P1, 1)] {
        let s = Scenario::new()
            .monarch(monarch)
            .battlefield(P0, &[FOREST])
            .permanent(P0, regalia.clone())
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        assert_eq!(queries::can_cast(&s, bolt, false, None), monarch == P0);
        let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
        assert!(s.stack.is_empty());
        assert_eq!(s.player(P0).mana_pool.total(), total);
    }
}

#[test]
fn emperor_crocodile_state_trigger() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[EMPEROR_CROCODILE, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "another creature: no trigger");
    let s = resolve_top(&s);
    // Rule 603.8: the game state matches: it triggers once, and not again
    // while it's on the stack, however often players get priority.
    assert_eq!(s.stack.len(), 1);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(s.find_in_graveyard(P0, &EMPEROR_CROCODILE).is_some());
}

/// Rule 603.8: a state trigger triggers as soon as the game matches it, even
/// for a moment while a spell resolves.
#[test]
fn a_state_trigger_sees_a_moment_between_two_instructions() {
    let flicker = CardDefinition::sorcery(OracleId::new("test-flicker"), "Flicker", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("it"),
            Effect::PutOntoBattlefield {
                what: Objects::named("it"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[EMPEROR_CROCODILE, BEAR_CUB])
        .card_in_hand(P0, flicker)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Flicker").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1, "no other creature for a moment");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &EMPEROR_CROCODILE).is_some());
}

#[test]
fn tyvar_counts_the_mana_a_creatures_mana_ability_produced() {
    // Rule 608.2p: the granted ability triggers once the mana ability has
    // resolved, and uses the stack itself (it adds no mana, 605.1b).
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_THE_BELLICOSE, LLANOWAR_ELVES])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = activate(&s, P0, elves, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(elves)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rules 106.12a / 607.2d: "whenever a land's ability causes you to add one
/// or more mana of the chosen color, add an additional one mana of that
/// color" (Caged Sun): green chosen, a Forest makes two {G} and a Mountain
/// one {R}.
#[test]
fn rule_106_12a_a_mana_trigger_for_the_chosen_color() {
    let sun = CardDefinition::artifact(OracleId::new("test-sun"), "Test Sun", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::TappedForManaOfChosenColor(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                vec![],
                Effect::produce(ManaProduce::ChosenColor {
                    count: Amount::Fixed(1),
                }),
            )
            .with_text("Whenever a land's ability causes you to add one or more mana of the chosen color, add an additional one mana of that color."),
        );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .card_in_hand(P0, sun)
        .build();
    let card = s.find_in_hand_named(P0, "Test Sun").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 4); // green
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let s = activate(&s, P0, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// "When you control no permanents of the chosen color, sacrifice this
/// creature" (Lurebound Scarecrow).
fn scarecrow() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-scarecrow"),
        "Test Scarecrow",
        "{0}",
        &["Scarecrow"],
        4,
        4,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::All(vec![
                Condition::ColorChosen,
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().you_control().chosen_color(),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 1,
                })),
            ])),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no permanents of the chosen color, sacrifice this creature."),
    )
}

/// Rules 603.8 / 603.4: a state trigger whose intervening "if" is false
/// doesn't trigger, however long its condition stays true.
#[test]
fn rule_603_4_a_state_trigger_checks_its_intervening_if() {
    let sleeper = CardDefinition::enchantment(OracleId::new("test-sleeper"), "Sleeper", "{0}")
        .with_ability(
            Ability::triggered_if(
                Trigger::State(Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::Controller),
                    n: 1,
                }),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(false),
                },
                vec![],
                Effect::Tap(Objects::This),
            )
            .with_text(
                "When you have 1 or more life, if this permanent is untapped, tap this permanent.",
            ),
        );
    let s = Scenario::new().permanent(P0, sleeper).build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let it = s.find_on_battlefield_named(P0, "Sleeper").unwrap();
    assert!(s.object(it).unwrap().tapped);
    assert!(s.stack.is_empty());
}

/// Rules 603.8 / 607.2d: a state trigger about "the chosen color" doesn't
/// trigger while no color was chosen (the permanent was put onto the
/// battlefield without its as-enters choice); once one was, it triggers
/// when the condition is met.
#[test]
fn rule_603_8_a_state_trigger_about_an_unchosen_color_never_triggers() {
    let s = Scenario::new()
        .permanent(P0, scarecrow())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.stack.is_empty(), "no color was chosen: no trigger");
    assert!(s.find_on_battlefield_named(P0, "Test Scarecrow").is_some());

    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .card_in_hand(P0, scarecrow())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Scarecrow").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = option(&s, P0, 4); // green
    assert!(s.stack.is_empty(), "a green permanent: no trigger");
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "no green permanent left: it triggers");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Test Scarecrow").is_none());
}

/// "Whenever a creature has four or more fuse counters on it, ..." (rule
/// 603.8): a state trigger for each such creature, which triggers again for
/// one only once it isn't waiting for that one, and not for the others.
#[test]
fn rule_603_8_a_state_trigger_for_each_permanent() {
    let fuse = || CounterKind::Named("fuse".into());
    let squad = CardDefinition::enchantment(OracleId::new("test-squad"), "Squad", "{0}")
        .with_ability(Ability::triggered(
            Trigger::StateOfEach(ObjectFilter::creature().with_counters_at_least(fuse(), 2)),
            vec![],
            Effect::Sequence(vec![
                Effect::RemoveCounters {
                    from: Objects::Triggering,
                    counter: fuse(),
                    count: Amount::Fixed(9),
                },
                Effect::gain_life(1),
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, squad.clone())
        .permanent(P0, squad)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &BEAR_CUB, fuse(), 2)
        .counters(P0, &LLANOWAR_ELVES, fuse(), 1)
        .counters(P1, &SERRA_ANGEL, fuse(), 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Both enchantments trigger for the Bear and for the Angel.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let mut s = s;
    let mut seen = s.stack.len();
    assert_eq!(seen, 4);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        assert!(s.stack.len() < seen, "none triggers again");
        seen = s.stack.len();
    }
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.object(bear).unwrap().counter(&fuse()), 0);
}

/// Rules 603.4 / 605.1b: a triggered mana ability's intervening "if" is
/// checked as it would trigger: "whenever you tap a land for mana, if you
/// control two or more creatures, add {G}".
#[test]
fn rule_603_4_a_triggered_mana_ability_with_an_intervening_if() {
    let grove = CardDefinition::enchantment(OracleId::new("test-grove"), "Test Grove", "{0}")
        .with_ability(
            Ability::triggered_if(
                Trigger::TappedForMana(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::Count,
                    },
                    n: 2,
                },
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
            )
            .with_text(
                "Whenever you tap a land for mana, if you control two or more creatures, add {G}.",
            ),
        );
    let made = |creatures: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .battlefield(P0, creatures)
            .permanent(P0, grove.clone())
            .build();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
        s.player(P0).mana_pool.total()
    };
    assert_eq!(made(&[BEAR_CUB]), 1);
    assert_eq!(made(&[BEAR_CUB, GRIZZLY_BEARS]), 2);
}

/// "Whenever a land you control is tapped for mana, put a counter on target
/// creature you control. If that creature shares a color with the mana that
/// land produced, you gain 1 life" (rules 106.12a, 105.2): it uses the stack
/// (it adds no mana, 605.1b) and knows what was produced; colorless mana
/// has no color. A delayed trigger it makes remembers it too (603.7c).
#[test]
fn a_trigger_knows_the_colors_of_the_mana_produced() {
    let camp = CardDefinition::artifact(OracleId::new("test-camp"), "Test Camp", "{0}")
        .with_ability(Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().sharing_color_with_mana_produced(),
                    },
                    Effect::gain_life(1),
                ),
                Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature().sharing_color_with_mana_produced(),
                        },
                        Effect::gain_life(10),
                    )),
                },
            ]),
        ));
    let two =
        |id: &str, cost: &str| CardDefinition::creature(OracleId::new(id), id, cost, &[], 2, 2);
    let s = Scenario::new()
        .battlefield(P0, &[STEAM_VENTS, FOREST, RELIQUARY_TOWER])
        .permanent(P0, camp)
        .permanent(P0, two("red-green", "{R}{G}"))
        .permanent(P0, two("gray", "{2}"))
        .build();
    let gains = |land: &OracleId, mana: ManaType, on: &str| {
        let land = s.find_on_battlefield(P0, land).unwrap();
        let ability = s
            .abilities_of(land)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .unwrap();
        let s = activate_for_mana(&s, P0, land, ability, Payment::default(), mana).unwrap();
        let on = s.find_on_battlefield_named(P0, on).unwrap();
        let s = choose_targets(&s, P0, vec![Target::Object(on)]);
        resolve_stack(&s).player(P0).life - 20
    };
    assert_eq!(gains(&STEAM_VENTS, ManaType::Red, "red-green"), 11);
    assert_eq!(gains(&STEAM_VENTS, ManaType::Blue, "red-green"), 0);
    assert_eq!(gains(&FOREST, ManaType::Green, "red-green"), 11);
    assert_eq!(gains(&FOREST, ManaType::Green, "gray"), 0);
    assert_eq!(gains(&RELIQUARY_TOWER, ManaType::Colorless, "red-green"), 0);
    assert_eq!(gains(&RELIQUARY_TOWER, ManaType::Colorless, "gray"), 0);
}

/// Rule 603.2d: "whenever [a land] is tapped for mana" abilities trigger an
/// additional time too, one that uses the stack and a triggered mana ability
/// (605.4a), whose mana is there at once.
#[test]
fn tapped_for_mana_abilities_trigger_an_additional_time() {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    let echo = CardDefinition::enchantment(OracleId::new("test-echo"), "Test Echo", "{0}")
        .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            cause: None,
        }));
    let both = CardDefinition::artifact(OracleId::new("test-both"), "Test Both", "{0}")
        .with_ability(Ability::triggered(
            Trigger::TappedForMana(land()),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::triggered(
            Trigger::TappedForMana(land()),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, both)
        .permanent(P0, echo)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_stack(&s).player(P0).life, 22);
}

/// "Whenever a player taps a land for mana, if this creature is tapped,
/// that player adds `mana`."
fn drowsy_grower(name: &str, mana: ManaProduce) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", &["Gremlin"], 3, 2).with_ability(
        Ability::triggered_if(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(true),
            },
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::produce(mana)),
            },
        ),
    )
}

/// Rules 603.4 / 605.4a: a triggered mana ability has an intervening "if"
/// checked as the land is tapped, and asks for no mana while it's false.
#[test]
fn rule_603_4_a_triggered_mana_ability_checks_its_intervening_if() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(
            P0,
            drowsy_grower("Grower", ManaProduce::any_combination(Amount::Fixed(1))),
        )
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let grower = s.find_on_battlefield_named(P0, "Grower").unwrap();
    let asked = |s: &GameState| queries::triggered_mana_asked(s, P0, forest, 0, None, &[]).len();
    assert_eq!(asked(&s), 0);
    let after = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 1);

    let mut s = s;
    s.object_mut(grower).unwrap().tapped = true;
    assert_eq!(asked(&s), 1);
    let chosen = Payment {
        additional: vec![AdditionalCost::TriggeredManaChoice {
            source: forest,
            mana: vec![ManaType::Black],
        }],
        ..Payment::default()
    };
    let after = activate(&s, P0, forest, 0, vec![], chosen).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 2);
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(after.stack.is_empty());
}

/// Rules 603.4 / 605.4a: the "if" is checked again as the ability resolves,
/// after the triggered mana abilities before it: one that untaps the
/// creature leaves its ability with nothing to do.
#[test]
fn rule_603_4_a_triggered_mana_ability_checks_its_if_again_as_it_resolves() {
    let waker = CardDefinition::enchantment(OracleId::new("test-waker"), "Waker", "{0}")
        .with_ability(Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
                Effect::Untap(Objects::Matching(ObjectFilter::creature())),
            ]),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, waker)
        .permanent(
            P0,
            drowsy_grower("Grower", ManaProduce::Fixed(vec![ManaType::Blue])),
        )
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let grower = s.find_on_battlefield_named(P0, "Grower").unwrap();
    let mut s = s;
    s.object_mut(grower).unwrap().tapped = true;
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert!(!s.object(grower).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// Rule 603.4: "its controller may add" isn't offered while the
/// intervening "if" is false.
#[test]
fn rule_603_4_optional_triggered_mana_is_offered_only_while_its_if_holds() {
    let mut offer = drowsy_grower("Grower", ManaProduce::Fixed(vec![ManaType::Blue]));
    if let Ability::Triggered(t) = &mut offer.abilities[0] {
        t.effect = Effect::ForEachPlayer {
            players: PlayerRef::Triggering,
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue]))),
            }),
        };
    }
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, offer)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let grower = s.find_on_battlefield_named(P0, "Grower").unwrap();
    let offered = |s: &GameState| {
        queries::mana_sources(s, P0)
            .into_iter()
            .find(|m| m.object == forest)
            .unwrap()
            .optional_mana_from
    };
    assert_eq!(offered(&s), vec![]);
    let mut s = s;
    s.object_mut(grower).unwrap().tapped = true;
    assert_eq!(offered(&s), vec![grower]);
}
