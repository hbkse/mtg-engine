//! Becoming a copy later (707.4) with copy exceptions (707.9a, 707.9c),
//! anchor words (614.12c) and crewing (702.122b-c).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// Rules 707.9b / 105.3: "except it's red in addition to its other
/// colors": the copy has the copied colors and red, as copiable values.
#[test]
fn a_copy_exception_may_add_a_color() {
    let copier = CardDefinition::sorcery(OracleId::new("test-copier"), "Test Copier", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: 1.into(),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions {
                add_colors: vec![Color::Red],
                ..Default::default()
            },
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, copier)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Copier").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let token = *s.battlefield.last().unwrap();
    assert_ne!(token, bear);
    let colors = s.characteristics(token).unwrap().colors.clone();
    assert!(colors.contains(&Color::Green) && colors.contains(&Color::Red));
    assert_eq!(colors.len(), 2);
}

/// Rules 707.9a / 707.9c / 707.4: Vesuvan Doppelganger keeps its color,
/// gains the upkeep ability, and later becomes a copy of something else.
#[test]
fn vesuvan_doppelganger() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM])
        .hand(P0, &[VESUVAN_DOPPELGANGER])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VESUVAN_DOPPELGANGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![cub]);
    let dop = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let c = s.characteristics(dop).unwrap();
    assert_eq!(c.colors, vec![Color::Blue], "707.9c: its own color");
    assert_eq!(s.power(dop), Some(2));
    // Its next upkeep: become a copy of the Wurm.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(wurm)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let c = s.characteristics(dop).unwrap();
    assert_eq!(c.name, "Siege Wurm");
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(s.power(dop), Some(5));
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_))),
        "it still has the upkeep ability"
    );
}

/// Rule 614.12c: Citadel Siege has only the chosen anchor word's ability.
#[test]
fn citadel_siege_khans() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CITADEL_SIEGE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &CITADEL_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(4));
}

/// Rules 702.122 / 702.122b-c / 702.122e: crewing taps the creatures ("crewed
/// by"), and "becomes crewed" triggers as the crew ability resolves.
#[test]
fn mobilizer_mech_becomes_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[MOBILIZER_MECH, SIEGE_WURM])
        .build();
    let mech = s.find_on_battlefield(P0, &MOBILIZER_MECH).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let crew = s
        .abilities_of(mech)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("Crew 3")))
        .unwrap();
    let s = activate(
        &s,
        P0,
        mech,
        crew,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![wurm])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.object(mech).unwrap().crewed_by, vec![wurm]);
    let s = resolve_top(&s);
    assert!(s.is_creature(mech));
    assert!(!s.stack.is_empty(), "the becomes-crewed trigger");
}

/// Rules 707.9e / 122.6a: "create a token that's a copy of target creature
/// you control, except it enters with an additional +1/+1 counter on it":
/// the token enters with the counter (and an "if it's a [type]" counter
/// only if the copy has that type, 707.9f).
#[test]
fn a_token_copy_enters_with_the_copy_effects_counters() {
    let mirror = |name: &str, when: CopyCountersIf| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    counters_if: vec![(when, CounterKind::PlusOnePlusOne, 1)],
                    ..Default::default()
                },
            },
        )
    };
    for (name, when, counters) in [
        ("test-mirror-always", CopyCountersIf::Always, 1),
        (
            "test-mirror-creature",
            CopyCountersIf::CopyIs(CardType::Creature),
            1,
        ),
        (
            "test-mirror-artifact",
            CopyCountersIf::CopyIs(CardType::Artifact),
            0,
        ),
    ] {
        let s = Scenario::new()
            .card_in_hand(P0, mirror(name, when))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new(name),
            vec![Target::Object(bears)],
            Payment::default(),
        ));
        let token = s
            .permanents()
            .find(|o| o.card.is_token)
            .expect("a token copy")
            .id;
        assert_eq!(
            s.object(token)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            counters,
            "{name}"
        );
    }
}

/// Rules 607.5a / 707.6: a permanent that becomes a copy has made no choice
/// for the abilities it copies: "the chosen type" is undefined, whatever it
/// chose for its own. Its own choice counts again once the copy effect ends,
/// and still does for an ability already on the stack (608.2h).
#[test]
fn a_copy_doesnt_use_the_choice_made_before_it_was_one() {
    let type_name = "Bear";
    let mirror = CardDefinition::artifact(OracleId::new("test-mirror"), "Test Mirror", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().chosen_type(),
            )],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ));
    let lord = CardDefinition::creature(
        OracleId::new("test-lord"),
        "Test Lord",
        "{0}",
        &[type_name],
        1,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().you_control().chosen_type(),
        1,
        1,
    ));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, mirror)
        .card_in_hand(P0, lord)
        .unknown_library(P1, 3)
        .build();
    let enter = |s: &GameState, id: &str, chosen: &str| {
        let s = resolve_top(&cast(s, P0, &OracleId::new(id), vec![], Payment::default()));
        name(&s, P0, chosen)
    };
    let s = enter(&s, "test-mirror", type_name);
    let s = enter(&s, "test-lord", "Elf");
    let mirror = bf(&s, P0, &OracleId::new("test-mirror"));
    let lord = bf(&s, P0, &OracleId::new("test-lord"));
    let cub = bf(&s, P0, &BEAR_CUB);
    let become_copy = |s: &GameState, of: ObjectId| {
        let target = vec![Target::Object(of)];
        activate(s, P0, mirror, 1, target, Payment::default())
    };
    let copy_name = |s: &GameState| s.characteristics(mirror).unwrap().name;
    // Twice, in response to itself: the lord first, then the cub.
    let s = become_copy(&become_copy(&s, cub).unwrap(), lord).unwrap();
    let s = resolve_top(&s);
    assert_eq!(copy_name(&s), "Test Lord");
    assert_eq!(pt(&s, cub), (2, 2), "the mirror's Bear isn't the copy's");
    let s = resolve_top(&s);
    assert_eq!(copy_name(&s), "Bear Cub");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(copy_name(&s), "Test Mirror");
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = resolve_top(&become_copy(&s, cub).expect("Bear is chosen again"));
    assert_eq!(copy_name(&s), "Bear Cub");
}

/// Rule 707.9e: "you may have this creature enter as a copy of any
/// creature on the battlefield ... it enters with additional counters on it
/// equal to the same number and kinds of counters the copied permanent has
/// on it".
#[test]
fn rule_707_9e_a_copy_enters_with_the_copied_permanents_counters() {
    let saboteur =
        CardDefinition::creature(OracleId::new("test-saboteur"), "Saboteur", "{0}", &[], 3, 3)
            .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
                of: ObjectFilter::creature(),
                except: CopyExceptions::default().with_copied_counters(),
                then: None,
            }));
    let s = Scenario::new()
        .card_in_hand(P0, saboteur)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("quest".into()), 1)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Saboteur").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![bear]);
    let copy = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("the copy");
    let o = s.object(copy).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 2);
    assert_eq!(o.counter(&CounterKind::Named("quest".into())), 1);
    assert_eq!(s.power(copy), Some(4));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2,
        "the original keeps its counters"
    );
}

/// Rules 707.9a / 707.9f: "enter as a copy of a permanent you control,
/// except ... if it's a creature, it ... has changeling": a copy of a
/// creature gains the ability, a copy of a noncreature doesn't.
#[test]
fn a_copy_gains_an_ability_only_if_it_has_the_type() {
    let mimic = CardDefinition::creature(OracleId::new("test-mimic"), "Mimic", "{0}", &[], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().you_control(),
            except: CopyExceptions {
                add_abilities_if: vec![(
                    CopyCountersIf::CopyIs(CardType::Creature),
                    Ability::Keyword(Keyword::Changeling),
                )],
                ..Default::default()
            },
            then: None,
        }));
    for (original, changeling) in [(GRIZZLY_BEARS, true), (SOL_RING, false)] {
        let s = Scenario::new()
            .card_in_hand(P0, mimic.clone())
            .battlefield(P0, std::slice::from_ref(&original))
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("test-mimic"),
            vec![],
            Payment::default(),
        ));
        let target = s.find_on_battlefield(P0, &original).unwrap();
        let s = match s.pending {
            Some(_) => choose(&s, P0, vec![target]),
            None => s,
        };
        let copy = s
            .permanents()
            .filter(|o| o.card.oracle_id == Some(original.clone()))
            .map(|o| o.id)
            .find(|id| *id != target)
            .expect("the copy");
        assert_eq!(
            s.has_keyword(copy, Keyword::Changeling),
            changeling,
            "{original}"
        );
    }
}

/// Rules 614.1c / 707.2 / 611.2a: "the next time one or more creatures
/// enter this turn, they enter as copies of the chosen creature": a
/// replacement a resolving effect creates, used up by one entering event;
/// the chosen creature is copied as it last existed once it has left.
#[test]
fn entering_as_a_copy_of_a_chosen_creature_that_left() {
    let reflect = CardDefinition::instant(OracleId::new("test-reflect"), "Reflect", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::creature(),
            },
            instead: Instead::NextTimeOnly(Box::new(Instead::EnterAsCopyOf(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
            ))),
        })]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, reflect)
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-reflect"),
        vec![Target::Object(cub)],
        Payment::default(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.object(cub).is_none());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "a copy of the Bear Cub as it last existed"
    );
}

/// Rules 707.9e / 122.6a / 608.2h: "create a token that's a copy of it. The
/// token enters with half that many +1/+1 counters on it, rounded down":
/// the number computed as the token is created.
#[test]
fn a_token_copy_enters_with_a_computed_number_of_counters() {
    let copier = CardDefinition::sorcery(OracleId::new("test-split"), "Test Split", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: 1.into(),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default().entering_with(
                CounterKind::PlusOnePlusOne,
                Amount::Half {
                    of: Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    }),
                    round_up: false,
                },
            ),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 5)
        .card_in_hand(P0, copier)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Split").unwrap();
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
    let copy = s
        .find_all_on_battlefield(P0, &GRIZZLY_BEARS)
        .into_iter()
        .find(|id| *id != bears)
        .unwrap();
    assert_eq!(
        s.object(copy)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Rules 614.1c / 614.12 / 707.5: "Raid — If you attacked this turn, you
/// may have this creature enter as a copy of any creature": the condition
/// is judged as it enters; without it, it enters as itself with no choice.
#[test]
fn rule_614_12_a_conditional_enter_as_a_copy() {
    let raider = CardDefinition::creature(OracleId::new("test-raider"), "Raider", "{0}", &[], 2, 2)
        .with_ability(Ability::as_long_as(
            Condition::you_attacked_this_turn(),
            StaticAbility::EntersAsCopy {
                of: ObjectFilter::creature(),
                except: CopyExceptions::default(),
                then: None,
            },
        ));
    let build = |attacked: bool| {
        Scenario::new()
            .card_in_hand(P0, raider.clone())
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attacked_this_turn(attacked)
            .build()
    };
    let cast_raider = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Raider").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = cast_raider(&build(false));
    assert!(s.pending.is_none(), "no copy offered");
    assert!(s.find_on_battlefield_named(P0, "Raider").is_some());

    let s = cast_raider(&build(true));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "a copy of the Bears"
    );
}

/// Rules 614.1c / 707.5: a permanent's static "creatures you control enter
/// as a copy of this creature" (Essence of the Wild): "this" is the source,
/// and the entering creature has its copiable values (so its own "enters"
/// abilities aren't there to trigger).
#[test]
fn rule_614_1c_creatures_enter_as_a_copy_of_this_creature() {
    let essence = CardDefinition::creature(
        OracleId::new("test-essence"),
        "Test Essence",
        "{0}",
        &["Avatar"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Enters {
            what: ObjectFilter::creature().you_control(),
        },
        instead: Instead::EnterAsCopyOf(ObjectFilter::attached_self()),
    }));
    let s = Scenario::new()
        .permanent(P0, essence)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let copies: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Test Essence")
        .collect();
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|id| s.power(*id) == Some(6)));
}

/// Rules 614.1c / 707.5 / 303.4: "nontoken creatures you control enter as a
/// copy of enchanted creature" (Infinite Reflection): the creature the
/// Aura is attached to.
#[test]
fn rule_614_1c_creatures_enter_as_a_copy_of_the_enchanted_creature() {
    let reflection = CardDefinition::aura(
        OracleId::new("test-reflection"),
        "Test Reflection",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Enters {
            what: ObjectFilter::creature().you_control().token(false),
        },
        instead: Instead::EnterAsCopyOf(ObjectFilter::attached()),
    }));
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, reflection)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-reflection"),
        vec![Target::Object(cub)],
        Payment::default(),
    ));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "a copy of the enchanted Bear Cub"
    );
}

/// Rules 614.1c / 707.5 / 707.2: "You may have this enter as a copy of a
/// card in your graveyard. If you do, it gains haste until end of turn": it
/// has haste as it enters, only this turn, and it isn't a copiable value.
#[test]
fn a_copy_gains_haste_until_end_of_turn_as_it_enters() {
    let doctor = CardDefinition::creature(OracleId::new("test-dr"), "Doctor", "{0}", &[], 3, 4)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
            except: CopyExceptions {
                until_end_of_turn: vec![Ability::Keyword(Keyword::Haste)],
                ..Default::default()
            },
            then: None,
        }));
    let clone = CardDefinition::creature(OracleId::new("test-clone"), "Clone", "{0}", &[], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature().you_control(),
            except: Default::default(),
            then: None,
        }));
    let s = Scenario::new()
        .card_in_hand(P0, doctor)
        .card_in_hand(P0, clone)
        .graveyard(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .build();
    let angel = s.player(P0).graveyard[0];
    let cast = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = cast(&s, "Doctor");
    // Declined, it's itself, without haste.
    let itself = choose(&s, P0, vec![]);
    let id = *itself.battlefield.last().unwrap();
    assert!(!itself.has_keyword(id, Keyword::Haste));
    assert_eq!(pt(&itself, id), (3, 4));
    let s = choose(&s, P0, vec![angel]);
    let copy = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(copy, Keyword::Haste) && s.has_keyword(copy, Keyword::Flying));
    let attacking = attack(&at_declare_attackers(&s), P0, &[copy], P1);
    assert!(attacking.object(copy).unwrap().is_attacking());
    let again = choose(&cast(&s, "Clone"), P0, vec![copy]);
    let id = *again.battlefield.last().unwrap();
    assert!(again.has_keyword(id, Keyword::Flying) && !again.has_keyword(id, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(copy, Keyword::Haste) && s.has_keyword(copy, Keyword::Flying));
}

/// Rule 707.9d: an ability defining a characteristic the copy effect sets
/// isn't copied: "except it's a black Zombie" of a changeling with devoid
/// has neither; "in addition to its other types" keeps changeling.
#[test]
fn rule_707_9d_characteristic_defining_abilities_of_what_is_set_arent_copied() {
    let shifter = CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Shifter",
        "{R}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Devoid]);
    let copy = |except: CopyExceptions| {
        let twin = CardDefinition::sorcery(OracleId::new("test-twin"), "Twin", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::CreateTokenCopies {
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except,
                tapped: false,
                attached_to: None,
            },
        );
        let s = Scenario::new()
            .permanent(P0, shifter.clone())
            .card_in_hand(P0, twin)
            .build();
        let original = s.find_on_battlefield_named(P0, "Shifter").unwrap();
        let card = s.find_in_hand_named(P0, "Twin").unwrap();
        let cast = cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(original)],
            Payment::default(),
        );
        let s = resolve_top(&cast.unwrap());
        let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
        s.characteristics(token).unwrap()
    };
    let zombie = copy(CopyExceptions {
        set_subtypes: Some(vec!["Zombie".into()]),
        set_colors: Some(vec![Color::Black]),
        ..Default::default()
    });
    assert!(zombie.has_subtype("Zombie") && !zombie.has_subtype("Goblin"));
    assert_eq!(zombie.colors, vec![Color::Black]);
    assert!(!zombie.has_printed_keyword(Keyword::Devoid));
    let also = copy(CopyExceptions {
        add_subtypes: vec!["Zombie".into()],
        ..Default::default()
    });
    assert!(also.has_subtype("Zombie") && also.has_subtype("Goblin"));
    assert!(also.has_printed_keyword(Keyword::Devoid));
}
