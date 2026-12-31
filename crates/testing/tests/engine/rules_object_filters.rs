//! Describing objects (rule 109, `ObjectFilter`): power and toughness
//! bounds computed as the check is made (608.2h), total power and
//! toughness, the greatest power among a player's creatures (208.1),
//! attacking alone (506.5), the defending player (508.5), sharing a
//! quality (105.1, 205.3m), what happened to an object this turn (700.1,
//! 603.10), becoming the target of an ability (115.1), equipped and
//! modified creatures (301.5a, 700.9, as they last existed), Auras and
//! Equipment attached to the same object (301.5, 303.4), and "enchanted
//! creature" of an Aura that left (608.2h), and an Equipment that was
//! attached to a source that left (603.10a), and "card" (108.2: not a
//! token, not a copy of a spell).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

/// Rule 702.122c: "whenever a Vehicle crewed by [this] this turn attacks":
/// a Vehicle whose crew cost this creature helped pay this turn, not one
/// crewed by another creature.
#[test]
fn a_vehicle_crewed_by_the_source_this_turn() {
    let pilot = CardDefinition::creature(
        OracleId::new("test-pilot"),
        "Test Pilot",
        "{1}",
        &["Pilot"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::attacks(
            ObjectFilter::permanent()
                .subtype("Vehicle")
                .crewed_by_source(),
        ),
        vec![],
        Effect::gain_life(3),
    ));
    let crew_and_attack = |by_pilot: bool| {
        let s = Scenario::new()
            .permanent(P0, pilot.clone())
            .battlefield(P0, &[ADVENTURERS_AIRSHIP, GRIZZLY_BEARS])
            .library(P0, &[FOREST, FOREST])
            .build();
        let ship = s.find_on_battlefield(P0, &ADVENTURERS_AIRSHIP).unwrap();
        let crew = if by_pilot {
            s.find_on_battlefield_named(P0, "Test Pilot").unwrap()
        } else {
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()
        };
        let i = ability_index(&s, ship, "Crew");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                ship,
                i,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Tap(vec![crew])],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        );
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let mut s = attack(&s, P0, &[ship], P1);
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match s.pending {
                Some(Decision::EffectChoice { .. }) => {
                    let card = s.player(P0).hand[0];
                    choose(&s, P0, vec![card])
                }
                _ => resolve_top(&s),
            };
        }
        s.player(P0).life
    };
    assert_eq!(crew_and_attack(true), 23);
    assert_eq!(crew_and_attack(false), 20);
}

/// Rules 603.10a / 701.3a: "attach an Equipment that was attached to
/// [this]" after it was sacrificed to pay the cost: the Equipment attached
/// to it as it last existed on the battlefield (unattached by then, 704.5n),
/// not one attached to something else. Zack Fair is the vehicle.
#[test]
fn an_equipment_that_was_attached_to_the_sacrificed_source() {
    let s = Scenario::new()
        .battlefield(P0, &[ZACK_FAIR, BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &ZACK_FAIR, CounterKind::PlusOnePlusOne, 1)
        .attached(P0, &LEONIN_SCIMITAR, P0, &ZACK_FAIR)
        .attached(P0, &LEONIN_SCIMITAR, P0, &BEAR_CUB)
        .mana(P0, ManaType::White, 1)
        .build();
    let zack = s.find_on_battlefield(P0, &ZACK_FAIR).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let scimitars = s.find_all_on_battlefield(P0, &LEONIN_SCIMITAR);
    let zacks = *scimitars
        .iter()
        .find(|e| s.object(**e).unwrap().attached_to == Some(zack))
        .unwrap();
    let bears = *scimitars.iter().find(|e| **e != zacks).unwrap();
    let i = ability_index(&s, zack, "Sacrifice Zack Fair");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            zack,
            i,
            vec![Target::Object(grizzly)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ZACK_FAIR).is_some());
    assert_eq!(s.object(zacks).unwrap().attached_to, Some(grizzly));
    assert_eq!(s.object(bears).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(grizzly, Keyword::Indestructible));
    assert_eq!(
        s.object(grizzly)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "Zack Fair's counters"
    );
    assert_eq!(s.power(grizzly), Some(4), "2 + counter + Scimitar");
}

fn creature(id: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), id, "{1}", subtypes, power, toughness)
}

fn zero() -> Cost {
    Cost::Mana(ManaCost::parse("{0}").unwrap())
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// Rule 608.2h: "can't be blocked by creatures with greater power"
/// (Prehistoric Pet): the bound is this creature's power as it's checked.
#[test]
fn power_bounds_computed_as_they_are_checked() {
    let pet =
        creature("pet", &[], 1, 2).with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power_amount(
                Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    1,
                ),
            )),
        }));
    let s = Scenario::new()
        .permanent(P0, pet)
        .permanent(P1, creature("small", &[], 1, 1))
        .permanent(P1, creature("big", &[], 2, 2))
        .build();
    let pet = named(&s, P0, "pet");
    assert!(!s.cant_be_blocked_by(pet, named(&s, P1, "small")));
    assert!(s.cant_be_blocked_by(pet, named(&s, P1, "big")));
}

/// Rule 608.2h: "destroy all creatures with toughness X or less" (Zero
/// Point Ballad).
#[test]
fn toughness_bounds_computed_as_they_are_checked() {
    let ballad = CardDefinition::sorcery(OracleId::new("test-ballad"), "Ballad", "{X}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().max_toughness_amount(Amount::X),
        )),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .permanent(P1, creature("thin", &[], 3, 2))
        .permanent(P1, creature("thick", &[], 1, 3))
        .card_in_hand(P0, ballad)
        .build();
    let card = s.find_in_hand_named(P0, "Ballad").unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card).x(2).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P1, "thin").is_none());
    assert!(s.find_on_battlefield_named(P1, "thick").is_some());
}

/// Rule 208.1: "a creature card with total power and toughness 5 or less"
/// (Meek Attack).
#[test]
fn total_power_and_toughness() {
    let s = Scenario::new()
        .card_in_hand(P0, creature("small", &[], 2, 3))
        .card_in_hand(P0, creature("large", &[], 3, 3))
        .build();
    let filter = ObjectFilter::card_in_hand()
        .with_type(CardType::Creature)
        .max_power_plus_toughness(5);
    assert_eq!(
        s.objects_matching(&filter, P0, None),
        vec![s.find_in_hand_named(P0, "small").unwrap()]
    );
}

/// Rule 208.1: "whenever a creature an opponent controls with the greatest
/// power among creatures that player controls dies" (Kraven the Hunter):
/// judged as it last existed, against the creatures still there.
#[test]
fn the_greatest_power_among_its_controllers_creatures() {
    let kraven = CardDefinition::enchantment(OracleId::new("test-kraven"), "Kraven", "{0}")
        .with_ability(Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .opponent_controls()
                    .greatest_power_among_its_controllers(),
            ),
            vec![],
            Effect::draw(1),
        ));
    let doom = || {
        CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let board = || {
        Scenario::new()
            .permanent(P0, kraven.clone())
            .permanent(P1, creature("big", &[], 4, 4))
            .permanent(P1, creature("small", &[], 1, 1))
            .unknown_library(P0, 5)
            .card_in_hand(P0, doom())
            .build()
    };
    let kill = |victim: &str| {
        let s = board();
        let card = s.find_in_hand_named(P0, "Doom").unwrap();
        let target = Target::Object(named(&s, P1, victim));
        let s = resolve_top(&cast_from(&s, P0, card, vec![target], Payment::default()).unwrap());
        s.stack.len()
    };
    assert_eq!(kill("big"), 1, "Kraven triggers");
    assert_eq!(kill("small"), 0);
}

/// Rule 506.5: "target creature you control that's attacking alone"
/// (Crowd of True Believers).
#[test]
fn attacking_alone() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = base.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = base.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let alone = ObjectFilter::creature().attacking_alone();
    let s = attack(&base, P0, &[bear], P1);
    assert_eq!(s.objects_matching(&alone, P0, None), vec![bear]);
    let s = attack(&base, P0, &[bear, lions], P1);
    assert!(s.objects_matching(&alone, P0, None).is_empty());
}

/// Rule 508.5: "defending player's graveyard" in an ability of an Aura on
/// an attacking creature (Chorale of the Void) means the player that
/// creature is attacking.
#[test]
fn the_defending_player_of_an_attacking_creature() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CELESTIAL_ARMOR, P0, &BEAR_CUB)
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[SIEGE_WURM])
        .build();
    let bear = base.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = base.find_on_battlefield(P0, &CELESTIAL_ARMOR).unwrap();
    let filter = ObjectFilter::card_in_graveyard()
        .with_type(CardType::Creature)
        .controlled_by(ControllerFilter::DefendingPlayer);
    let wurm = base.find_in_graveyard(P1, &SIEGE_WURM).unwrap();
    assert!(
        base.objects_matching(&filter, P0, Some(aura)).is_empty(),
        "no defending player before it attacks"
    );
    let s = attack(&base, P0, &[bear], P1);
    assert_eq!(s.objects_matching(&filter, P0, Some(aura)), vec![wurm]);
    assert_eq!(s.objects_matching(&filter, P0, Some(bear)), vec![wurm]);
}

/// Rule 105.1: "hexproof from each of its colors" (Tam, Mindful
/// First-Year): sources that share a color with the protected creature
/// can't target it.
#[test]
fn hexproof_from_sources_sharing_a_color() {
    let ward = Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).shares(
        SharedQuality::Color,
        ObjectFilter::in_zone(FilterZone::Any).this(),
    ));
    let doom = |cost: &str| {
        CardDefinition::instant(OracleId::new("test-doom"), "Doom", cost).spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let red_creature = CardDefinition::creature(OracleId::new("test-red"), "Red", "{R}", &[], 1, 1)
        .with_ability(ward);
    let cast_with = |cost: &str| {
        let s = Scenario::new()
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 1)
            .permanent(P0, red_creature.clone())
            .card_in_hand(P1, doom(cost))
            .active_player(P1)
            .build();
        let card = s.find_in_hand_named(P1, "Doom").unwrap();
        let target = Target::Object(named(&s, P0, "Red"));
        cast_from(&s, P1, card, vec![target], Payment::from_pool())
    };
    assert!(cast_with("{R}").is_err(), "a red spell shares its color");
    assert!(cast_with("{G}").is_ok());
}

/// Rule 205.3m: "creatures they control that don't share a creature type
/// with the chosen creature" (Winnowing).
#[test]
fn sharing_a_creature_type_with_another_object() {
    let s = Scenario::new()
        .permanent(P0, creature("elf", &["Elf", "Warrior"], 1, 1))
        .permanent(P0, creature("warrior", &["Human", "Warrior"], 1, 1))
        .permanent(P0, creature("goblin", &["Goblin"], 1, 1))
        .build();
    let elf = named(&s, P0, "elf");
    let filter = ObjectFilter::creature().shares(
        SharedQuality::CreatureType,
        ObjectFilter::permanent().with(Predicate::ObjectIn(vec![elf])),
    );
    let mut found = s.objects_matching(&filter, P0, None);
    found.sort();
    let mut expected = vec![elf, named(&s, P0, "warrior")];
    expected.sort();
    assert_eq!(found, expected);
}

/// Rule 205.3m: "that don't share a creature type with the chosen creature
/// they control" (Winnowing): each creature against the one its own
/// controller controls.
#[test]
fn sharing_a_creature_type_with_one_its_controller_controls() {
    let s = Scenario::new()
        .permanent(P0, creature("elf leader", &["Elf"], 1, 1))
        .permanent(P0, creature("elf", &["Elf"], 1, 1))
        .permanent(P1, creature("goblin leader", &["Goblin"], 1, 1))
        .permanent(P1, creature("other elf", &["Elf"], 1, 1))
        .build();
    let leaders = vec![named(&s, P0, "elf leader"), named(&s, P1, "goblin leader")];
    let filter = ObjectFilter::creature().shares_with_its_controllers(
        SharedQuality::CreatureType,
        ObjectFilter::permanent().with(Predicate::ObjectIn(leaders.clone())),
    );
    let mut found = s.objects_matching(&filter, P0, None);
    found.sort();
    let mut expected = vec![leaders[0], leaders[1], named(&s, P0, "elf")];
    expected.sort();
    assert_eq!(found, expected, "not P1's Elf: P1's leader is a Goblin");
}

/// Rules 700.1 / 603.10: "that dealt damage this turn" (Red Guardian) and
/// "put there from the battlefield this turn" (Supper for Spiders), read
/// from the turn's events.
#[test]
fn what_happened_to_an_object_this_turn() {
    let pinger = creature("pinger", &[], 1, 1).with_ability(Ability::activated(
        vec![zero()],
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(1),
        },
    ));
    let s = Scenario::new()
        .permanent(P1, pinger)
        .permanent(P1, creature("idle", &[], 1, 1))
        .battlefield(P0, &[SAVANNAH_LIONS])
        .graveyard(P0, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let pinger = named(&s, P1, "pinger");
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let dealt = ObjectFilter::creature().that_dealt_damage_this_turn();
    assert!(s.objects_matching(&dealt, P0, None).is_empty());
    let s = activate(
        &s,
        P1,
        pinger,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.objects_matching(&dealt, P0, None), vec![pinger]);
    // Destroy the Savannah Lions: it was put into the graveyard from the
    // battlefield this turn; the Bear Cub was there already.
    let s = activate(
        &s,
        P1,
        pinger,
        0,
        vec![Target::Object(lions)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let died = ObjectFilter::card_in_graveyard().put_into_graveyard_from_battlefield_this_turn();
    assert_eq!(
        s.objects_matching(&died, P0, None),
        vec![s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap()]
    );
}

/// Rule 700.1: "each creature you control that you've put one or more
/// +1/+1 counters on this turn" (Kid Loki) and "if it's the first time
/// that creature has become tapped this turn" (Captain America, Living
/// Legend): counting this turn's events about the object.
#[test]
fn counting_events_about_an_object_this_turn() {
    let trainer = CardDefinition::artifact(OracleId::new("test-trainer"), "Trainer", "{0}")
        .with_ability(Ability::activated(
            vec![zero()],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ))
        .with_ability(Ability::activated(
            vec![zero()],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::Untap(Objects::Target(0)),
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, trainer)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let trainer = named(&s, P0, "Trainer");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let pump = |s: &GameState, who: ObjectId| {
        resolve_top(
            &activate(
                s,
                P0,
                trainer,
                0,
                vec![Target::Object(who)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let s = pump(&pump(&s, bear), lions);
    let countered = ObjectFilter::creature().events_this_turn(
        EventFilter::new(EventKind::CountersPut)
            .by(Who::You)
            .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne)),
        EventRole::Object,
    );
    let mut found = s.objects_matching(&countered, P0, None);
    found.sort();
    let mut both = vec![bear, lions];
    both.sort();
    assert_eq!(found, both, "counters you put on any creature");
    assert!(s.objects_matching(&countered, P1, None).is_empty());

    let first_tap = ObjectFilter::creature().with(Predicate::EventsThisTurn {
        event: Box::new(EventFilter::new(EventKind::Tapped)),
        role: EventRole::Object,
        min: 1,
        max: Some(1),
        window: Window::ThisTurn,
    });
    let tap = |s: &GameState| {
        resolve_top(
            &activate(
                s,
                P0,
                trainer,
                1,
                vec![Target::Object(bear)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let s = tap(&s);
    assert_eq!(s.objects_matching(&first_tap, P0, None), vec![bear]);
    let s = tap(&s);
    assert!(s.objects_matching(&first_tap, P0, None).is_empty());
}

/// Rules 608.2c / 700.1: "if you put +1/+1 counters on five Dragons this
/// way" (Call the Spirit Dragons) counts the different objects the
/// resolving spell put counters on (`Predicate::EventsThisTurn` with
/// `Window::ThisResolution`): one given two counters is one, and one given
/// a counter earlier in the turn isn't counted.
#[test]
fn objects_an_event_happened_to_this_resolution() {
    let plus_one = |i| Effect::PutCounters {
        on: Objects::Target(i),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
    };
    let given_counters_this_way = Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::creature().with(Predicate::EventsThisTurn {
                event: Box::new(
                    EventFilter::new(EventKind::CountersPut)
                        .by(Who::You)
                        .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne)),
                ),
                role: EventRole::Object,
                min: 1,
                max: None,
                window: Window::ThisResolution,
            }),
        ),
        what: Aggregate::Count,
    };
    let at_least = |n| Condition::AmountAtLeast {
        amount: given_counters_this_way.clone(),
        n,
    };
    let first = CardDefinition::sorcery(OracleId::new("test-first"), "First", "{0}")
        .spell(vec![TargetSpec::creature()], plus_one(0));
    let second = CardDefinition::sorcery(OracleId::new("test-second"), "Second", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::seq(vec![
            plus_one(0),
            plus_one(0),
            plus_one(1),
            Effect::when(at_least(2), Effect::gain_life(5)),
            Effect::when(at_least(3), Effect::gain_life(100)),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, first)
        .card_in_hand(P0, second)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand_named(P0, "First").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    let card = s.find_in_hand_named(P0, "Second").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear), Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 25, "two creatures this way, not three");
    // Outside a resolution, nothing happened "this way".
    assert_eq!(s.evaluate_amount(&given_counters_this_way, P0, None), 0);
}

/// Rule 115.1: "whenever a player or permanent becomes the target of an
/// ability you control" (Loki, God of Mischief): players too, abilities
/// only.
#[test]
fn becoming_the_target_of_an_ability() {
    let loki = CardDefinition::enchantment(OracleId::new("test-loki"), "Loki", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .by(Who::You)
                    .with(EventPredicate::TargetedByAbility(true)),
            ),
            vec![],
            Effect::draw(1),
        ),
    );
    let drain = |effect_target: TargetSpec| {
        CardDefinition::artifact(OracleId::new("test-drain"), "Drain", "{0}").with_ability(
            Ability::activated(
                vec![zero()],
                vec![effect_target],
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
            ),
        )
    };
    let bolt = CardDefinition::instant(OracleId::new("test-bolt"), "Bolt", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, loki)
        .permanent(P0, drain(TargetSpec::player()))
        .card_in_hand(P0, bolt)
        .unknown_library(P0, 3)
        .build();
    let drain = named(&s, P0, "Drain");
    let by_ability = activate(
        &s,
        P0,
        drain,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(
        by_ability.stack.len(),
        2,
        "Loki triggers on a player target"
    );
    let card = s.find_in_hand_named(P0, "Bolt").unwrap();
    let by_spell = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap();
    assert_eq!(by_spell.stack.len(), 1, "not for a spell");
}

/// Rule 115.1: "whenever a player or permanent becomes the target of ...":
/// a player (`TargetIsPlayer`) or a permanent (an object filter), but not
/// a card in a graveyard.
#[test]
fn a_player_or_permanent_becoming_a_target() {
    let by_you = || EventFilter::new(EventKind::Targeted).by(Who::You);
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(by_you().with(EventPredicate::TargetIsPlayer)),
                Trigger::On(by_you().object(ObjectFilter::permanent())),
            ]),
            vec![],
            Effect::draw(1),
        ));
    let wand = |name: &'static str, target: TargetSpec| {
        CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
            Ability::activated(vec![zero()], vec![target], Effect::draw(0)),
        )
    };
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, wand("Player Wand", TargetSpec::player()))
        .permanent(
            P0,
            wand(
                "Permanent Wand",
                TargetSpec::object(ObjectFilter::permanent()),
            ),
        )
        .permanent(
            P0,
            wand(
                "Grave Wand",
                TargetSpec::object(ObjectFilter::card_in_graveyard()),
            ),
        )
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let dead_bear = s.player(P1).graveyard[0];
    let targets = |name: &str, target: Target| {
        activate(
            &s,
            P0,
            named(&s, P0, name),
            0,
            vec![target],
            Payment::default(),
        )
        .unwrap()
        .stack
        .len()
    };
    assert_eq!(targets("Player Wand", Target::Player(P1)), 2, "a player");
    assert_eq!(
        targets("Permanent Wand", Target::Object(bear)),
        2,
        "a permanent"
    );
    assert_eq!(
        targets("Grave Wand", Target::Object(dead_bear)),
        1,
        "not a card in a graveyard"
    );
}

/// Rule 115.1: "whenever you cast a spell that targets one or more
/// creatures, those creatures ...": the objects the triggering spell
/// targets.
#[test]
fn the_objects_a_spell_targets() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().targeting(ObjectFilter::creature()),
            ),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().targeted_by(Objects::Triggering)),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(5), "the targeted one");
    assert_eq!(s.power(lions), Some(2));
}

/// Rule 108.3: "owned by that player" under "for each player": the owner
/// is compared with the player `ForEachPlayer` binds, like "controlled by
/// that player".
#[test]
fn owned_by_that_player() {
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{1}").with_ability(
        Ability::activated(
            vec![zero()],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().owned_by(ControllerFilter::ThatPlayer),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    },
                )),
            },
        ),
    );
    let s = Scenario::new()
        .permanent(P0, relic)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let relic = named(&s, P0, "Relic");
    let s = resolve_top(&activate(&s, P0, relic, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1, "its owner draws");
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// Rule 301.5a: "equipped creatures" are those with an Equipment attached;
/// an Aura doesn't make a creature equipped.
#[test]
fn equipped_creatures() {
    let banner =
        CardDefinition::enchantment(OracleId::new("banner"), "banner", "{0}").with_ability(
            Ability::anthem(ObjectFilter::creature().equipped(true), 1, 1),
        );
    let s = Scenario::new()
        .permanent(P0, banner)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &UNTAMED_HUNGER, P1, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let enchanted = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3), "equipped: +1/+1");
    assert_eq!(s.power(lions), Some(2), "unequipped");
    assert_eq!(s.power(enchanted), Some(4), "enchanted only: +2/+1");
}

/// Rules 700.9 / 603.10a: "whenever a modified creature you control leaves
/// the battlefield" judges the creature as it last existed: its counters,
/// the Equipment attached to it, and the Auras its controller controlled
/// enchanting it, those destroyed along with it included; an Aura that
/// left earlier doesn't count.
#[test]
fn modified_as_the_permanent_last_existed() {
    let watcher = CardDefinition::enchantment(OracleId::new("watcher"), "watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::creature().you_control().modified(true)),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ));
    let destroy = |what: ObjectFilter| {
        CardDefinition::sorcery(OracleId::new("test-destroy"), "destroy", "{0}")
            .spell(vec![], Effect::Destroy(Objects::Matching(what)))
    };
    let life_after = |s: &GameState, what: ObjectFilter| {
        let s = Scenario::new().card_in_hand(P0, destroy(what)).add_to(s);
        let spell = s.find_in_hand_named(P0, "destroy").unwrap();
        let mut s = apply(
            &s,
            GameAction::cast(P0, spell)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s.player(P0).life
    };
    let creatures = ObjectFilter::creature();
    let creatures_and_auras = ObjectFilter::permanent().any_of(vec![
        ObjectFilter::creature(),
        ObjectFilter::permanent().subtype("Aura"),
    ]);

    // Equipped: the Equipment stays, attached to the old object until
    // state-based actions.
    let s = Scenario::new()
        .permanent(P0, watcher.clone())
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .build();
    assert_eq!(life_after(&s, creatures.clone()), 21);

    // Enchanted by its controller's Aura, both destroyed together.
    let s = Scenario::new()
        .permanent(P0, watcher.clone())
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &UNTAMED_HUNGER, P0, &BEAR_CUB)
        .build();
    assert_eq!(life_after(&s, creatures_and_auras.clone()), 21);
    // The same, with the Aura destroyed first (an older object).
    let s = Scenario::new()
        .permanent(P0, watcher.clone())
        .attached(P0, &UNTAMED_HUNGER, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let aura = s.find_on_battlefield(P0, &UNTAMED_HUNGER).unwrap();
    assert!(aura < s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    assert_eq!(life_after(&s, creatures_and_auras), 21);

    // An opponent's Aura doesn't modify it (700.9).
    let s = Scenario::new()
        .permanent(P0, watcher.clone())
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &UNTAMED_HUNGER, P0, &BEAR_CUB)
        .build();
    assert_eq!(life_after(&s, creatures.clone()), 20);

    // The Aura was destroyed earlier: the creature wasn't modified as it
    // left.
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &UNTAMED_HUNGER, P0, &BEAR_CUB)
        .build();
    let s = Scenario::new()
        .card_in_hand(P0, destroy(ObjectFilter::permanent().subtype("Aura")))
        .add_to(&s);
    let spell = s.find_in_hand_named(P0, "destroy").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, spell)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &UNTAMED_HUNGER).is_none());
    assert_eq!(life_after(&s, creatures), 20);
}

/// Rules 301.5 / 303.4: "for each Aura and Equipment attached to it" in an
/// Aura's ability: those attached to the creature it enchants, itself
/// included.
#[test]
fn attached_to_the_same_object_as_the_source() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &WITH_GREAT_POWER, P0, &BEAR_CUB)
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .attached(P0, &UNTAMED_HUNGER, P0, &SAVANNAH_LIONS)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // 2/2, +2/+2 for each of the two (not the Aura on the Lions).
    assert_eq!(s.power(bear), Some(6));
    assert_eq!(s.toughness(bear), Some(6));
}

/// Rules 608.2h / 113.7a: "{5}, Sacrifice this Aura: Exile enchanted
/// creature": the Aura is gone by the time the ability resolves, and
/// "enchanted creature" is the creature it enchanted as it last existed.
#[test]
fn enchanted_creature_of_an_aura_sacrificed_as_a_cost() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &UNEASY_ALLIANCE, P1, &BEAR_CUB)
        .build();
    let aura = s.find_on_battlefield(P0, &UNEASY_ALLIANCE).unwrap();
    let index = ability_index(&s, aura, "Sacrifice this Aura");
    let s = activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &UNEASY_ALLIANCE).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

#[test]
fn each_of_those_targets_with_a_quality() {
    // Rule 115.1: Winter Blast taps two targets and deals 2 damage only to
    // the targeted flyer, not to the untargeted one.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P1, &[BELLTOWER_SPHINX, BELLTOWER_SPHINX, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .hand(P0, &[WINTER_BLAST])
        .build();
    let sphinxes = s.find_all_on_battlefield(P1, &BELLTOWER_SPHINX);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_x(
        &s,
        P0,
        &WINTER_BLAST,
        vec![Target::Object(sphinxes[0]), Target::Object(bear)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);

    assert_eq!(s.object(sphinxes[0]).unwrap().damage, 2);
    assert_eq!(s.object(sphinxes[1]).unwrap().damage, 0);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert!(s.object(bear).unwrap().tapped);
}

/// Rule 208.1: "target non-Elf creature whose power and toughness aren't
/// equal" (Gilt-Leaf Winnower).
#[test]
fn power_and_toughness_equal_or_not() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let unequal = ObjectFilter::creature().power_equals_toughness(false);
    assert_eq!(
        s.objects_matching(&unequal, P0, None),
        vec![s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap()]
    );
}

/// Rule 302.6: "a creature the active player has controlled continuously
/// since the beginning of the turn" (Nettling Imp, Siren's Call); one that
/// came under its controller's control this turn doesn't count.
#[test]
fn controlled_continuously_since_the_turn_began() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let since = ObjectFilter::creature().controlled_since_turn_began(true);
    assert_eq!(s.objects_matching(&since, P0, None), vec![lions]);
    let new = ObjectFilter::creature().controlled_since_turn_began(false);
    assert_eq!(s.objects_matching(&new, P0, None), vec![bear]);
}

/// Rules 301.5 / 303.4: "that isn't enchanted", "each Aura attached to
/// [it]", and an attachment chain: "the creature [enchanted Equipment] is
/// attached to".
#[test]
fn attached_to_and_having_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &PACIFISM, P1, &BEAR_CUB)
        .attached(P0, &BASILISK_COLLAR, P0, &SAVANNAH_LIONS)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let collar = s.find_on_battlefield(P0, &BASILISK_COLLAR).unwrap();
    let creatures = |f: ObjectFilter| s.objects_matching(&f, P0, None);
    assert_eq!(
        creatures(ObjectFilter::creature().enchanted(true)),
        vec![bear]
    );
    assert_eq!(
        creatures(ObjectFilter::creature().enchanted(false)),
        vec![lions]
    );
    let on_bear = ObjectFilter::permanent().attached_to(ObjectFilter::creature().named("Bear Cub"));
    assert_eq!(creatures(on_bear), vec![pacifism]);
    // Artificer's Hex: an Aura enchanting the Collar looks through it.
    let hex_view = ObjectFilter::creature()
        .has_attached(ObjectFilter::permanent().with(Predicate::ObjectIn(vec![collar])));
    assert_eq!(creatures(hex_view), vec![lions]);
}

/// Rules 301.5 / 601.2c: "destroy all Equipment attached to that creature"
/// (Blastfire Bolt) and "attach target Aura attached to a creature to
/// another creature" (Crown of the Ages): a filter about the object at a
/// target index, the second target judged against the first.
#[test]
fn attached_to_a_target_and_another_than_its_host() {
    let bolt = CardDefinition::instant(OracleId::new("test-blast"), "Test Blast", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Equipment")
                .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
        )),
    );
    let crown = CardDefinition::instant(OracleId::new("test-crown"), "Test Crown", "{0}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::creature()),
            ),
            TargetSpec::object(ObjectFilter::creature().with(Predicate::Not(Box::new(
                Predicate::HasAttached(Box::new(
                    ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                )),
            )))),
        ],
        Effect::Attach {
            what: Objects::Target(0),
            to: Objects::Target(1),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, bolt)
        .card_in_hand(P0, crown)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &BASILISK_COLLAR, P0, &SAVANNAH_LIONS)
        .attached(P0, &PACIFISM, P1, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let crown = s.find_in_hand_named(P0, "Test Crown").unwrap();
    let to = |host| {
        cast_from(
            &s,
            P0,
            crown,
            vec![Target::Object(pacifism), Target::Object(host)],
            Payment::from_pool(),
        )
    };
    assert!(to(bear).is_err(), "not the creature it's attached to");
    let moved = resolve_top(&to(lions).unwrap());
    assert_eq!(moved.object(pacifism).unwrap().attached_to, Some(lions));

    let blast = s.find_in_hand_named(P0, "Test Blast").unwrap();
    let blasted = resolve_top(
        &cast_from(
            &s,
            P0,
            blast,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(blasted.find_on_battlefield(P0, &BASILISK_COLLAR).is_none());
    assert!(blasted.find_on_battlefield(P0, &PACIFISM).is_some());
}

/// Rule 406.3: "face-up exiled cards you own" (Mirror of Fate).
#[test]
fn face_up_and_face_down_exiled_cards() {
    let hide = CardDefinition::sorcery(OracleId::new("test-hide"), "Test Hide", "{0}").spell(
        vec![],
        Effect::ExileFaceDown(Objects::Matching(
            ObjectFilter::card_in_graveyard().named("Bear Cub"),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P0, hide)
        .graveyard(P0, &[BEAR_CUB])
        .exile(P0, &[SAVANNAH_LIONS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Hide").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let up = s.objects_matching(&ObjectFilter::card_in_exile().face_down(false), P0, None);
    let down = s.objects_matching(&ObjectFilter::card_in_exile().face_down(true), P0, None);
    assert_eq!((up.len(), down.len()), (1, 1));
    assert_eq!(s.object(up[0]).unwrap().card.name, "Savannah Lions");
}

/// Rule 605.1a: "lands with mana abilities" (Power Sink); a creature can
/// have one too.
#[test]
fn with_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let f = ObjectFilter::permanent().with_mana_ability();
    let mut found = s.objects_matching(&f, P0, None);
    found.sort();
    let mut want = vec![
        s.find_on_battlefield(P0, &FOREST).unwrap(),
        s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap(),
    ];
    want.sort();
    assert_eq!(found, want);
}

/// Rule 202.3: "the creature you each control with the greatest mana
/// value" (Juxtapose): each player's own, ties included.
#[test]
fn greatest_mana_value_among_its_controllers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let f = ObjectFilter::creature()
        .greatest_mana_value_among_its_controllers(ObjectFilter::creature());
    let mut names: Vec<String> = s
        .objects_matching(&f, P0, None)
        .into_iter()
        .map(|id| {
            format!(
                "{}:{}",
                s.object(id).unwrap().controller.0,
                s.object(id).unwrap().card.name
            )
        })
        .collect();
    names.sort();
    assert_eq!(names, vec!["0:Serra Angel", "1:Bear Cub"]);
}

/// Rule 401.1: "exile all but the bottom card of target player's library"
/// (Nicol Bolas, the Arisen).
#[test]
fn all_but_the_bottom_card_of_a_library() {
    let s = Scenario::new()
        .library(P1, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let f = ObjectFilter::card_in_library()
        .owned_by(ControllerFilter::Opponent)
        .bottom_of_library(false);
    let found = s.objects_matching(&f, P0, None);
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|id| s.object(*id).unwrap().card.name != "Bear Cub")
    );
}

/// Rule 120.1: "has hexproof as long as it hasn't dealt damage yet"
/// (Palladia-Mors): any damage, not only combat damage.
#[test]
fn has_dealt_damage_of_any_kind() {
    let pinger = CardDefinition::creature(OracleId::new("test-pinger"), "Pinger", "{0}", &[], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{0}: Pinger deals 1 damage to any target."),
        );
    let s = Scenario::new().permanent(P0, pinger).build();
    let pinger = named(&s, P0, "Pinger");
    let fresh = ObjectFilter::creature().dealt_damage(false);
    assert_eq!(s.objects_matching(&fresh, P0, None), vec![pinger]);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.objects_matching(&fresh, P0, None).is_empty());
    assert!(!s.object(pinger).unwrap().dealt_combat_damage);
}

/// Rule 611.3a: "each creature gets +1/+1 for each other creature on the
/// battlefield that shares at least one creature type with it" (Coat of
/// Arms): the filter is relative to each creature it affects.
#[test]
fn a_filter_relative_to_the_affected_object() {
    let others_sharing = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().not_affected().shares(
            SharedQuality::CreatureType,
            ObjectFilter::creature().affected(),
        )),
        what: Aggregate::Count,
    };
    let coat = CardDefinition::artifact(OracleId::new("test-coat"), "Test Coat", "{0}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature(),
            power: others_sharing.clone(),
            toughness: others_sharing,
        }));
    let s = Scenario::new()
        .permanent(P0, coat)
        .permanent(P0, creature("warrior", &["Goblin", "Warrior"], 1, 1))
        .permanent(P1, creature("shaman", &["Goblin", "Shaman"], 1, 1))
        .permanent(P1, creature("elf", &["Elf"], 1, 1))
        .permanent(P0, creature("other warrior", &["Human", "Warrior"], 1, 1))
        .build();
    let power = |p, n: &str| s.power(named(&s, p, n)).unwrap();
    assert_eq!(power(P0, "warrior"), 3, "the shaman and the other warrior");
    assert_eq!(power(P1, "shaman"), 2);
    assert_eq!(power(P1, "elf"), 1);
    assert_eq!(power(P0, "other warrior"), 2);
}

#[test]
fn whose_controller_controls_a_permanent() {
    // Rule 110.2: "target creature whose controller controls an Island".
    let tap = CardDefinition::instant(OracleId::new("test-island-tap"), "Island Tap", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .whose_controller_controls(ObjectFilter::permanent().subtype("Island")),
        )],
        Effect::Tap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, tap)
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .build();
    let spell = s.find_in_hand_named(P0, "Island Tap").unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(mine)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(theirs)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(theirs).unwrap().tapped);
}

/// Rules 113.1 / 113.12: "a creature [card] with no abilities": a
/// permanent's abilities are its current ones, an ability an effect grants
/// included; a card elsewhere has its printed ones.
#[test]
fn a_creature_with_no_abilities() {
    let flier = CardDefinition::creature(OracleId::new("test-flier"), "Flier", "{1}", &[], 1, 1)
        .with_keywords(&[Keyword::Flying]);
    let count = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::Count,
    };
    // "Target creature gains flying. You gain 1 life for each creature
    // with no abilities and 10 for each creature card with no abilities in
    // your graveyard."
    let census = CardDefinition::instant(OracleId::new("test-census"), "Census", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Minus(
                    Box::new(count(ObjectFilter::creature().with_no_abilities())),
                    Box::new(Amount::Scaled(
                        Box::new(count(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .you_control()
                                .with_no_abilities(),
                        )),
                        -10,
                    )),
                ),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P0, flier.clone())
        .graveyard(P0, &[BEAR_CUB])
        .card_in_graveyard(P0, flier)
        .card_in_hand(P0, census)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Census").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(cub)], Payment::default()).unwrap(),
    );
    // Only the Grizzly Bears on the battlefield; the Bear Cub card in the
    // graveyard.
    assert_eq!(s.player(P0).life, 20 + 1 + 10);
}

/// "Whenever you cast a spell, if it's the first instant spell, the first
/// sorcery spell, or the first Otter spell other than [this] you've cast
/// this turn" (Alania): one trigger whose spell filter is `any_of`
/// alternatives each counting only its own kind of spell (rule 601.2i),
/// the spell that became this permanent not among "other" Otter spells
/// (rules 201.5, 400.7).
fn first_of_a_kind_watcher() -> CardDefinition {
    let first = |among: ObjectFilter| ObjectFilter::spell().nth_among_spells_this_turn(1, among);
    let spell = ObjectFilter::spell().any_of(vec![
        first(ObjectFilter::spell().any_type(&[CardType::Instant])),
        first(ObjectFilter::spell().any_type(&[CardType::Sorcery])),
        first(ObjectFilter::spell().subtype("Otter").other()),
    ]);
    CardDefinition::creature(
        OracleId::new("test-otter-watcher"),
        "Test Otter Watcher",
        "{0}",
        &["Otter"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, spell),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast a spell, if it's the first ..."),
    )
}

fn zero_cost(name: &str, kind: CardType, subtypes: &[&str]) -> CardDefinition {
    let mut card = match kind {
        CardType::Instant => CardDefinition::instant(OracleId::new(name), name, "{0}"),
        CardType::Sorcery => CardDefinition::sorcery(OracleId::new(name), name, "{0}"),
        _ => CardDefinition::creature(OracleId::new(name), name, "{0}", &[], 1, 1),
    }
    .with_subtypes(subtypes);
    if matches!(kind, CardType::Instant | CardType::Sorcery) {
        card = card.spell(vec![], Effect::Sequence(vec![]));
    }
    card
}

#[test]
fn the_first_spell_of_each_kind_this_turn() {
    let s = Scenario::new()
        .permanent(P0, first_of_a_kind_watcher())
        .card_in_hand(P0, zero_cost("Instant A", CardType::Instant, &[]))
        .card_in_hand(P0, zero_cost("Instant B", CardType::Instant, &[]))
        .card_in_hand(P0, zero_cost("Sorcery A", CardType::Sorcery, &[]))
        .build();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
    };
    let s = cast_named(&s, "Instant A");
    assert_eq!(s.stack.len(), 2, "the first instant");
    let s = resolve_top(&resolve_top(&s));
    let s = cast_named(&s, "Sorcery A");
    assert_eq!(s.stack.len(), 2, "the first sorcery, after an instant");
    let s = resolve_top(&resolve_top(&s));
    let s = cast_named(&s, "Instant B");
    assert_eq!(s.stack.len(), 1, "the second instant");
}

/// A spell that is the first of two kinds triggers the ability once.
#[test]
fn a_spell_first_of_two_kinds_triggers_once() {
    let s = Scenario::new()
        .permanent(P0, first_of_a_kind_watcher())
        .card_in_hand(
            P0,
            zero_cost("Otter Instant", CardType::Instant, &["Otter"]),
        )
        .build();
    let card = s.find_in_hand_named(P0, "Otter Instant").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "one trigger for the first instant and Otter"
    );
}

/// Rules 201.5 / 400.7: the watcher cast this turn was an Otter spell, but
/// not one "other than" it: the next Otter spell is the first such.
#[test]
fn the_spell_that_became_this_isnt_another_spell() {
    let s = Scenario::new()
        .card_in_hand(P0, first_of_a_kind_watcher())
        .card_in_hand(P0, zero_cost("Otter A", CardType::Creature, &["Otter"]))
        .card_in_hand(P0, zero_cost("Otter B", CardType::Creature, &["Otter"]))
        .build();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
    };
    let s = resolve_top(&cast_named(&s, "Test Otter Watcher"));
    let s = cast_named(&s, "Otter A");
    assert_eq!(s.stack.len(), 2, "the first Otter spell other than it");
    let s = resolve_top(&resolve_top(&s));
    let s = cast_named(&s, "Otter B");
    assert_eq!(s.stack.len(), 1, "the second");
}

/// Rule 108.2: a "card" is a Magic card or an object represented by one: a
/// spell cast from a card is, a copy of a spell (707.10) isn't, and neither
/// is the token that copy becomes (111.1).
#[test]
fn a_card_is_neither_a_copy_of_a_spell_nor_a_token() {
    let marker = |filter: ObjectFilter, subtype: &str| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_subtypes: vec![subtype.to_string()],
                ..Default::default()
            },
        })
    };
    let marks = CardDefinition::enchantment(OracleId::new("test-marks"), "Test Marks", "{0}")
        .with_ability(marker(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .represented_by_card(),
            "Goblin",
        ))
        .with_ability(marker(
            ObjectFilter::creature().represented_by_card(),
            "Elf",
        ));
    let s = Scenario::new()
        .permanent(P0, marks)
        .hand(P0, &[SAVANNAH_LIONS, CHOREOGRAPHED_SPARKS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let lions_spell = spell_at(&s, 0);
    let sparks = s.find_in_hand(P0, &CHOREOGRAPHED_SPARKS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, sparks)
            .targets(vec![Target::Object(lions_spell)])
            .modes(vec![1])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let copy = spell_at(&s, 1);
    assert!(s.object(copy).unwrap().is_copy);
    let has = |s: &GameState, id: ObjectId, t: &str| s.characteristics(id).unwrap().has_subtype(t);
    assert!(!has(&s, copy, "Goblin"), "a copy of a spell isn't a card");
    assert!(
        has(&s, lions_spell, "Goblin"),
        "a spell cast from a card is"
    );
    let s = resolve_top(&resolve_top(&s));
    let lions: Vec<(ObjectId, bool)> = s
        .permanents()
        .filter(|o| o.card.name == "Savannah Lions")
        .map(|o| (o.id, o.card.is_token))
        .collect();
    assert_eq!(lions.len(), 2);
    for (id, token) in lions {
        assert_eq!(has(&s, id, "Elf"), !token);
    }
}

/// Rules 608.2h / 113.7a: "each creature with the same name as this" (not
/// a different name from it) once this has left the battlefield compares
/// with its name as it last existed (Cylian Sunsinger's ruling).
#[test]
fn rule_608_2h_the_same_name_as_a_source_that_left() {
    let singer = CardDefinition::creature(
        OracleId::new("test-singer"),
        "Singer",
        "{0}",
        &["Elf"],
        2,
        2,
    )
    .with_ability(Ability::activated(
        vec![Cost::SacrificeThis],
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().with(Predicate::Not(Box::new(
                Predicate::DifferentNameFrom(Box::new(ObjectFilter::attached_self())),
            )))),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ));
    let s = Scenario::new()
        .permanent(P0, singer.clone())
        .permanent(P0, singer)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let singers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Singer")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&act(&s, GameAction::activate(P0, singers[0], 0).build()));
    assert!(s.object(singers[0]).is_none());
    assert_eq!(s.power(singers[1]), Some(5));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
}

/// Rule 201.2c: "[an enchantment] that doesn't have the same name as
/// another permanent you control": the object judged isn't one of the
/// others it's compared with.
#[test]
fn a_different_name_from_other_permanents_ignores_the_object_itself() {
    let enchantment = |name: &str| {
        CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}")
    };
    let spell = CardDefinition::instant(OracleId::new("test-pick"), "Pick", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control()
                .different_name_from(ObjectFilter::permanent().you_control()),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, enchantment("Alpha"))
        .permanent(P0, enchantment("Beta"))
        .permanent(P0, enchantment("Beta"))
        .card_in_hand(P0, spell)
        .build();
    let alpha = s.find_on_battlefield_named(P0, "Alpha").unwrap();
    let beta = s.find_on_battlefield_named(P0, "Beta").unwrap();
    let card = s.find_in_hand_named(P0, "Pick").unwrap();
    assert!(
        cast_from(&s, P0, card, vec![Target::Object(beta)], Payment::default()).is_err(),
        "another Beta shares its name"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(alpha)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Alpha").is_none());
}

/// Rules 303.4 / 613.4c: "the number of cards in its controller's
/// graveyard" on an Aura is the enchanted creature's controller's, counted
/// continuously: it follows a change of control.
#[test]
fn cards_in_the_enchanted_creatures_controllers_graveyard() {
    let aura = CardDefinition::aura(
        OracleId::new("test-conversion"),
        "Conversion",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_controller_of_attached(),
                ),
                what: Aggregate::Count,
            }),
            -1,
        ),
        toughness: Amount::Fixed(0),
    }));
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSAL_DREADMAW])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[FOREST, FOREST, FOREST])
        .card_in_hand(P0, aura)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dreadmaw = s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).unwrap();
    let card = s.find_in_hand_named(P0, "Conversion").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(dreadmaw)])
            .payment(Payment::default())
            .build(),
    ));
    // One card in P0's graveyard.
    assert_eq!(s.characteristics(dreadmaw).unwrap().power, Some(5));
    // Now P1's three.
    let s = give_away(&s, P0, dreadmaw);
    assert_eq!(s.characteristics(dreadmaw).unwrap().power, Some(3));
}

/// Rules 506.1 / 400.7: "target creature card in your graveyard that
/// wasn't put there this combat" (`ObjectFilter::events_during` with
/// `Window::ThisCombat`, excepted): a card that died this combat can't be
/// chosen, one that died before combat can.
#[test]
fn a_card_not_put_into_the_graveyard_this_combat() {
    let kill = |id: &str| {
        CardDefinition::instant(OracleId::new(id), id, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let raise = CardDefinition::instant(OracleId::new("test-raise"), "test-raise", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature)
                .except(ObjectFilter::in_zone(FilterZone::Any).events_during(
                    EventFilter::new(EventKind::ZoneChange).to(FilterZone::Graveyard),
                    EventRole::Object,
                    Window::ThisCombat,
                )),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P0, kill("test-kill-a"))
        .card_in_hand(P0, kill("test-kill-b"))
        .card_in_hand(P0, raise)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let a = s.find_in_hand_named(P0, "test-kill-a").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, a, vec![Target::Object(bears)], Payment::from_pool()).unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let b = s.find_in_hand_named(P0, "test-kill-b").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, b, vec![Target::Object(giant)], Payment::from_pool()).unwrap(),
    );
    let raise = s.find_in_hand_named(P0, "test-raise").unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            raise,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            raise,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 702.29a / 702.29f: "a card with a cycling ability" includes cards
/// with typecycling, and no others.
#[test]
fn cards_with_a_cycling_ability_include_typecycling() {
    let cycler = CardDefinition::instant(OracleId::new("test-cycler"), "Test Cycler", "{1}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::cycling("{2}"));
    let typecycler = CardDefinition::creature(
        OracleId::new("test-typecycler"),
        "Test Typecycler",
        "{3}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(Ability::typecycling("Forest", "{2}"));
    let s = Scenario::new()
        .card_in_graveyard(P0, cycler)
        .card_in_graveyard(P0, typecycler)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let with =
        ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Cycling, true);
    assert_eq!(s.objects_matching(&with, P0, None).len(), 2);
}

/// `Predicate::AnyOf` whose alternatives each carry several predicates ("a
/// red creature card or an artifact creature card"): an object matches when
/// all of one alternative's predicates hold, in hand and on the
/// battlefield; a green creature matches neither.
#[test]
fn any_of_alternatives_with_several_predicates_each() {
    let in_hand = ObjectFilter::card_in_hand().any_of(vec![
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .color(Color::Red),
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            // A second `with_type` would mean "or" (`ObjectFilter::with_type`).
            .with(Predicate::Type(vec![CardType::Artifact])),
    ]);
    let on_battlefield = ObjectFilter::permanent().any_of(vec![
        ObjectFilter::creature().color(Color::Red),
        ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
    ]);
    let counter = |filter: ObjectFilter, name: &str| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(filter),
                    what: Aggregate::Count,
                },
            },
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, counter(in_hand.clone(), "Count Hand"))
        .card_in_hand(P0, counter(on_battlefield, "Count Field"))
        .hand(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER, LIGHTNING_BOLT],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .build();
    let hand = s
        .find_in_hand(P0, &OracleId::new("test-Count Hand"))
        .unwrap();
    let after = resolve_top(&cast_from(&s, P0, hand, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        after.player(P0).life,
        22,
        "Hill Giant and Ornithopter in hand"
    );
    let field = s
        .find_in_hand(P0, &OracleId::new("test-Count Field"))
        .unwrap();
    let after = resolve_top(&cast_from(&s, P0, field, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        after.player(P0).life,
        22,
        "Hill Giant and Ornithopter on the battlefield"
    );
    // As choices: Purphoros, Bronze-Blooded's "a red creature card or an
    // artifact creature card from your hand".
    let choose = CardDefinition::sorcery(OracleId::new("test-Choose"), "Choose", "{0}").spell(
        vec![],
        Effect::ChooseObjects {
            add_to_chosen: false,
            chooser: PlayerRef::Controller,
            filter: in_hand,
            count: Amount::Fixed(1),
            per_type: false,
            up_to: true,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, choose)
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .build();
    let card = s.find_in_hand(P0, &OracleId::new("test-Choose")).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("a choice: {:?}", s.pending);
    };
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(candidates.len(), 2);
    assert!(!candidates.contains(&bears), "not the green creature");
}

/// "Destroy target creature if it has the least power or is tied for
/// least power among creatures on the battlefield" (Wretched Banquet;
/// rule 208.1, `Aggregate::LeastPower`): a creature tied for least power
/// is destroyed, and the target counts itself.
#[test]
fn rule_208_1_the_least_power_among_creatures() {
    let banquet = || {
        CardDefinition::sorcery(OracleId::new("test-banquet"), "Test Banquet", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature()
                    .with(Predicate::IsTarget(0))
                    .max_power_amount(Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature()),
                        what: Aggregate::LeastPower,
                    }),
            )),
        )
    };
    let kill = |victim: &str| {
        let s = Scenario::new()
            .permanent(P0, creature("Test Weak", &[], 1, 4))
            .permanent(P1, creature("Test Tied", &[], 1, 1))
            .permanent(P1, creature("Test Strong", &[], 3, 3))
            .card_in_hand(P0, banquet())
            .build();
        let card = s.find_in_hand_named(P0, "Test Banquet").unwrap();
        let owner = if victim == "Test Weak" { P0 } else { P1 };
        let target = Target::Object(named(&s, owner, victim));
        let s = resolve_top(&cast_from(&s, P0, card, vec![target], Payment::default()).unwrap());
        s.find_on_battlefield_named(owner, victim).is_none()
    };
    assert!(kill("Test Tied"), "tied for least power");
    assert!(kill("Test Weak"));
    assert!(!kill("Test Strong"));
}

/// "Destroy the creature with the least power ... If two or more creatures
/// are tied for least power, you choose one of them" (Porphyry Nodes;
/// rules 208.1, 608.2d): a choice among those tied only.
#[test]
fn rule_608_2d_choose_among_creatures_tied_for_least_power() {
    let least = ObjectFilter::creature().max_power_amount(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature()),
        what: Aggregate::LeastPower,
    });
    let nodes = CardDefinition::sorcery(OracleId::new("test-nodes"), "Test Nodes", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, least, 1).named("chosen"),
            Effect::destroy_no_regeneration(Objects::named("chosen")),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, creature("Test One", &[], 1, 4))
        .permanent(P1, creature("Test Other", &[], 1, 1))
        .permanent(P1, creature("Test Strong", &[], 3, 3))
        .card_in_hand(P0, nodes)
        .build();
    let card = s.find_in_hand_named(P0, "Test Nodes").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("a choice among the tied creatures: {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let other = named(&s, P1, "Test Other");
    let s = choose(&s, P0, vec![other]);
    assert!(s.find_on_battlefield_named(P1, "Test Other").is_none());
    assert!(s.find_on_battlefield_named(P0, "Test One").is_some());
}

/// Rule 107.4f: "a spell with {H} in its mana cost" (Rage Extractor): a
/// Phyrexian symbol of any color, hybrid Phyrexian included; a plain or
/// hybrid colored symbol isn't one.
#[test]
fn rule_107_4f_a_phyrexian_mana_symbol_in_the_mana_cost() {
    let card = |name: &str, cost: &str| {
        CardDefinition::creature(OracleId::new(name), name, cost, &[], 1, 1)
    };
    let s = Scenario::new()
        .card_in_hand(P0, card("Test Phyrexian", "{1}{B/P}"))
        .card_in_hand(P0, card("Test Hybrid Phyrexian", "{R/G/P}"))
        .card_in_hand(P0, card("Test Red", "{1}{R}"))
        .card_in_hand(P0, card("Test Hybrid", "{R/G}"))
        .build();
    let filter = ObjectFilter::card_in_hand().phyrexian_mana_in_cost();
    let mut found = s.objects_matching(&filter, P0, None);
    found.sort();
    let mut expected = vec![
        s.find_in_hand_named(P0, "Test Phyrexian").unwrap(),
        s.find_in_hand_named(P0, "Test Hybrid Phyrexian").unwrap(),
    ];
    expected.sort();
    assert_eq!(found, expected);
}

/// Rules 602.1 / 107.5: "target creature that has an activated ability
/// with {T} in its cost" (Magewright's Stone): a mana ability counts; an
/// ability without {T}, or one whose cost taps other creatures, doesn't.
#[test]
fn rule_107_5_an_activated_ability_with_the_tap_symbol_in_its_cost() {
    let elf =
        creature("Test Tapper", &[], 1, 1).with_ability(Ability::tap_for_mana(ManaType::Green));
    let pumper = creature("Test Pumper", &[], 1, 1).with_ability(
        Ability::activated(vec![zero()], vec![], Effect::draw(1)).with_text("{0}: Draw a card."),
    );
    let convoker = creature("Test Convoker", &[], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control().tapped(false),
                1,
            )],
            vec![],
            Effect::draw(1),
        )
        .with_text("Tap an untapped creature you control: Draw a card."),
    );
    let s = Scenario::new()
        .permanent(P0, elf)
        .permanent(P0, pumper)
        .permanent(P0, convoker)
        .build();
    let filter = ObjectFilter::creature().with_tap_ability();
    assert_eq!(
        s.objects_matching(&filter, P0, None),
        vec![named(&s, P0, "Test Tapper")]
    );
}

/// Rules 201.2 / 700.1: "a spell from your hand ... if it has the same
/// name as a spell that was cast this turn" (Twinning Glass): judged by
/// the cast spell as it was cast, after it has resolved.
#[test]
fn rule_201_2_the_same_name_as_a_spell_cast_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let filter = ObjectFilter::card_in_hand().shares_with_events(
        SharedQuality::Name,
        EventFilter::cast(Who::Any, ObjectFilter::in_zone(FilterZone::Any)),
        Window::this_turn(),
    );
    assert!(
        s.objects_matching(&filter, P0, None).is_empty(),
        "nothing cast yet"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.objects_matching(&filter, P0, None),
        vec![s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap()]
    );
}

use mtg_engine::effect::{CardDestination, CardSource, RestDestination};

/// Rule 201.2: "a spell from your hand ... if it has the same name as a
/// spell that was cast this turn" (Twinning Glass): judged against the
/// spells as they were cast, though they've left the stack, whoever cast
/// them.
#[test]
fn a_card_with_the_same_name_as_a_spell_cast_this_turn() {
    let glass = CardDefinition::artifact(OracleId::new("test-glass"), "Test Glass", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().shares_with_events(
                    SharedQuality::Name,
                    EventFilter::new(EventKind::SpellCast),
                    Window::ThisTurn,
                ),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ));
    let s = Scenario::new()
        .permanent(P0, glass)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let glass = s.find_on_battlefield_named(P0, "Test Glass").unwrap();
    let offered = |s: &GameState| -> Vec<ObjectId> {
        let s = resolve_top(&activate(s, P0, glass, 0, vec![], Payment::default()).unwrap());
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => candidates.clone(),
            _ => vec![],
        }
    };
    // Nothing cast yet.
    assert!(offered(&s).is_empty());
    // A Bolt, resolved and gone to the graveyard.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(
        offered(&s),
        vec![s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap()]
    );
}

/// "If this card is in a graveyard, effects from spells named [name] count
/// it as a card named [name]" (rule 201.2): only a spell with that name
/// counts it so, and only in a graveyard; an ability asking for the name, or
/// a spell with another, doesn't.
#[test]
fn a_card_in_a_graveyard_counted_as_named_by_spells_of_that_name() {
    let copycat = || {
        creature("copycat", &["Cat"], 1, 1).with_ability(Ability::Static(
            StaticAbility::CountedAsNamed {
                name: "Kindle".to_string(),
            },
        ))
    };
    let counting = Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_graveyard().named("Kindle")),
            what: Aggregate::Count,
        },
    };
    let spell = |id: &str, name: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{id}")), name, "{0}")
            .spell(vec![], counting.clone())
    };
    let s = Scenario::new()
        .permanent(P0, copycat())
        .card_in_graveyard(P0, copycat())
        .card_in_graveyard(P1, copycat())
        .card_in_graveyard(P1, spell("kindle", "Kindle"))
        .card_in_hand(P0, spell("kindle", "Kindle"))
        .card_in_hand(P0, spell("other", "Other"))
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("test-counter"), "Counter", "{0}")
                .with_ability(Ability::activated(vec![], vec![], counting.clone())),
        )
        .build();
    let after = |s: GameState| resolve_top(&s).player(P0).life;
    let play = |name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        after(cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    assert_eq!(play("Kindle"), 23, "one Kindle and two counted as one");
    assert_eq!(play("Other"), 21, "the spell isn't named Kindle");
    let counter = named(&s, P0, "Counter");
    assert_eq!(
        after(activate(&s, P0, counter, 0, vec![], Payment::default()).unwrap()),
        21,
        "not a spell"
    );
}

/// Rule 205.3m: "a creature card from your hand that shares a creature type
/// with each creature tapped this way": with both, not necessarily the same
/// type.
#[test]
fn sharing_a_creature_type_with_each_of_several() {
    let c = |name: &str, types: &[&str]| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{0}",
            types,
            1,
            1,
        )
    };
    let gateway = CardDefinition::artifact(OracleId::new("test-gateway"), "Gateway", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control().tapped(false),
                2,
            )],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: mtg_engine::effect::CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Creature)
                    .shares_with_each(
                        SharedQuality::CreatureType,
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with(Predicate::Is(Objects::PaidForCost)),
                    ),
                min: 0,
                max: 1,
                destination: mtg_engine::effect::CardDestination::Battlefield,
                rest: mtg_engine::effect::RestDestination::Stay,
                together: vec![],
            },
        ));
    let s = Scenario::new()
        .permanent(P0, gateway)
        .permanent(P0, c("Elf Wizard", &["Elf", "Wizard"]))
        .permanent(P0, c("Human Warrior", &["Human", "Warrior"]))
        .card_in_hand(P0, c("Elf Warrior", &["Elf", "Warrior"]))
        .card_in_hand(P0, c("Elf", &["Elf"]))
        .build();
    let on = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![
            on("Elf Wizard"),
            on("Human Warrior"),
        ])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, on("Gateway"), 0, vec![], payment).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    let elf_warrior = s.find_in_hand_named(P0, "Elf Warrior").unwrap();
    assert_eq!(*candidates, vec![elf_warrior]);
    let s = choose(&s, P0, vec![elf_warrior]);
    assert!(s.find_on_battlefield_named(P0, "Elf Warrior").is_some());
}

/// Rules 702.16a / 702.16h / 702.5a: "with protection from [color]" finds a
/// protection whose quality is that color, alone, among several or chosen;
/// "with enchant creature" finds exactly that enchant ability.
#[test]
fn rule_702_16a_filters_for_a_protection_and_an_enchant_ability() {
    use mtg_engine::target::{FilterZone, Predicate};
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let creature = |name: &'static str, from: Vec<ObjectFilter>| {
        from.into_iter().fold(
            CardDefinition::creature(OracleId::new(name), name, "{0}", &["Knight"], 1, 1),
            |c, f| c.with_ability(Ability::ProtectionFrom(f)),
        )
    };
    let aura = |name: &'static str, enchant: ObjectFilter| {
        CardDefinition::aura(OracleId::new(name), name, "{0}", enchant)
    };
    let s = Scenario::new()
        .permanent(P0, creature("Black", vec![any().color(Color::Black)]))
        .permanent(
            P0,
            creature("Both", vec![any().color(Color::Red).color(Color::Black)]),
        )
        .permanent(
            P0,
            creature("Goblins", vec![any().color(Color::Black).subtype("Goblin")]),
        )
        .permanent(P0, creature("Everything", vec![any()]))
        .card_in_hand(P0, aura("Plain", ObjectFilter::creature()))
        .card_in_hand(P0, aura("Yours", ObjectFilter::creature().you_control()))
        .card_in_hand(
            P0,
            aura(
                "Land",
                ObjectFilter::permanent().with(Predicate::Type(vec![CardType::Land])),
            ),
        )
        .build();
    // What an effect exiling them finds.
    let names = |f: ObjectFilter| -> Vec<String> {
        let sweep = CardDefinition::instant(OracleId::new("sweep"), "Sweep", "{0}")
            .spell(vec![], Effect::exile(Objects::Matching(f)));
        let s = Scenario::new().card_in_hand(P0, sweep).add_to(&s);
        let card = s.find_in_hand_named(P0, "Sweep").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        exiled_owned_by(&s, P0)
            .into_iter()
            .map(|id| s.object(id).unwrap().card.name.clone())
            .collect()
    };
    let protected = |c| names(ObjectFilter::creature().with_protection_from(c));
    assert_eq!(protected(Color::Black), ["Black", "Both"]);
    assert_eq!(protected(Color::Red), ["Both"]);
    assert!(protected(Color::White).is_empty());
    assert_eq!(
        names(ObjectFilter::card_in_hand().with_enchant(ObjectFilter::creature())),
        ["Plain"]
    );
}

/// Rules 605.1a-b: a mana ability is one activated without a target that
/// could add mana, or one triggered by a mana ability that could: "without
/// mana abilities" leaves out both. One triggered the same way that adds
/// no mana isn't one (106.12a), nor is one triggered by something else.
#[test]
fn rule_605_1b_with_a_triggered_mana_ability() {
    let artifact = |name: &str, ability: Ability| {
        CardDefinition::artifact(OracleId::new(name), name, "{1}").with_ability(ability)
    };
    let green = || Effect::add_mana(ManaType::Green);
    let hush = CardDefinition::sorcery(OracleId::new("test-hush"), "Test Hush", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_mana_ability(),
        )),
    );
    let tapped = || Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land));
    let s = Scenario::new()
        .permanent(P0, artifact("Rock", Ability::tap_for_mana(ManaType::Green)))
        .permanent(
            P0,
            artifact("Lens", Ability::triggered(tapped(), vec![], green())),
        )
        .permanent(
            P0,
            artifact(
                "Needle",
                Ability::triggered(tapped(), vec![], Effect::gain_life(1)),
            ),
        )
        .permanent(
            P0,
            artifact(
                "Clock",
                Ability::triggered(Trigger::your_upkeep(), vec![], green()),
            ),
        )
        .card_in_hand(P0, hush)
        .build();
    let card = s.find_in_hand_named(P0, "Test Hush").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let has = |name: &str| s.find_on_battlefield_named(P0, name).is_none();
    assert_eq!(
        ["Rock", "Lens", "Needle", "Clock"].map(has),
        [true, true, false, false]
    );
}

/// An artifact with one activated ability, of these targets.
fn device(name: &str, cost: &str, target: TargetSpec, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
            vec![target],
            effect,
        ),
    )
}

/// Rules 602.1 / 113.3b: "whenever a creature you control becomes the target
/// of an activated ability": anyone's, a copy of one (707.10), and one given
/// new targets (115.7), but no triggered ability and no spell.
#[test]
fn becoming_the_target_of_an_activated_ability() {
    let watch = CardDefinition::enchantment(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::creature().you_control())
                    .with(EventPredicate::TargetedByActivatedAbility),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let pump = || Effect::pump(0, 1, 1);
    let greeter =
        CardDefinition::artifact(OracleId::new("test-greeter"), "Greeter", "{0}").with_ability(
            Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature()], pump()),
        );
    let growth = CardDefinition::instant(OracleId::new("test-growth"), "Growth", "{0}")
        .spell(vec![TargetSpec::creature()], pump());
    let any_ability = TargetSpec::stack_ability;
    let s = Scenario::new()
        .permanent(P0, watch)
        .permanent(P0, device("Horn", "{0}", TargetSpec::creature(), pump()))
        .permanent(P1, device("Drum", "{0}", TargetSpec::creature(), pump()))
        .permanent(
            P0,
            device(
                "Echo",
                "{0}",
                TargetSpec::own_stack_ability(false),
                Effect::CopyAbility {
                    target: Objects::Target(0),
                },
            ),
        )
        .permanent(
            P0,
            device("Shunt", "{0}", any_ability(), Effect::change_target(0)),
        )
        .card_in_hand(P0, greeter)
        .card_in_hand(P0, growth)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let on = |p, id| Target::Object(s.find_on_battlefield(p, id).unwrap());
    let (cub, lions, giant) = (
        on(P0, &BEAR_CUB),
        on(P0, &SAVANNAH_LIONS),
        on(P1, &HILL_GIANT),
    );
    let use_it = |s: &GameState, p, name, target| {
        let source = s.find_on_battlefield_named(p, name).unwrap();
        activate(s, p, source, 0, vec![target], Payment::default()).unwrap()
    };
    let gained = |s: &GameState| resolve_stack(s).player(P0).life - 20;
    // Yours and the opponent's; not on their creature.
    let horn = use_it(&s, P0, "Horn", cub);
    assert_eq!(gained(&horn), 1);
    let theirs = use_it(&act(&s, GameAction::pass(P0)), P1, "Drum", cub);
    assert_eq!(gained(&theirs), 1);
    let away = use_it(&s, P0, "Horn", giant);
    assert_eq!(gained(&away), 0);
    // No spell, no triggered ability.
    let growth = s.find_in_hand_named(P0, "Growth").unwrap();
    let spell = cast_from(&s, P0, growth, vec![cub], Payment::default()).unwrap();
    assert_eq!(gained(&spell), 0);
    let greeter = s.find_in_hand_named(P0, "Greeter").unwrap();
    let greeting = cast_from(&s, P0, greeter, vec![], Payment::default()).unwrap();
    let greeting = choose_targets(&resolve_top(&greeting), P0, vec![cub]);
    assert_eq!(greeting.stack.len(), 1);
    assert_eq!(gained(&greeting), 0);
    // A copy, given a new target.
    let ability = |s: &GameState| Target::Object(s.stack[0].ability_id.unwrap());
    let copying = resolve_top(&use_it(&away, P0, "Echo", ability(&away)));
    assert_eq!(gained(&choose_targets(&copying, P0, vec![lions])), 1);
    assert_eq!(gained(&choose_targets(&copying, P0, vec![giant])), 0);
    // The ability itself, given a new target.
    let shunted = resolve_top(&use_it(&away, P0, "Shunt", ability(&away)));
    assert_eq!(gained(&choose_targets(&shunted, P0, vec![lions])), 1);
}

/// Rules 601.2f / 602.2b: "the first activated ability you activate during
/// your turn that targets a creature you control costs {2} less": earlier
/// activations count with the targets they were activated with, as those
/// were then.
#[test]
fn the_first_activation_that_targets_a_creature_you_control() {
    let first = StaticAbility::activation_cost_reduction(
        ObjectFilter::in_zone(FilterZone::Any),
        Amount::Fixed(2),
    )
    .that_target(ObjectFilter::creature().you_control())
    .activated_by(Who::You);
    let none_yet = Condition::All(vec![
        Condition::YourTurn,
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::new(EventKind::AbilityActivated)
                .by(Who::You)
                .with(EventPredicate::TargetedCreatureOf(Who::You)),
            window: Window::ThisTurn,
        })),
    ]);
    let lab = CardDefinition::enchantment(OracleId::new("test-lab"), "Lab", "{0}")
        .with_ability(Ability::as_long_as(none_yet, first));
    let horn = || device("Horn", "{2}", TargetSpec::creature(), Effect::pump(0, 1, 1));
    let s = Scenario::new()
        .permanent(P0, lab)
        .permanent(P0, horn())
        .permanent(P1, horn())
        .permanent(
            P0,
            device(
                "Shunt",
                "{0}",
                TargetSpec::stack_ability(),
                Effect::change_target(0),
            ),
        )
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let on = |p, id| s.find_on_battlefield(p, id).unwrap();
    let (cub, lions, giant) = (
        on(P0, &BEAR_CUB),
        on(P0, &SAVANNAH_LIONS),
        on(P1, &HILL_GIANT),
    );
    let blow = |s: &GameState, p: PlayerId, target, mana| {
        let mut s = s.clone();
        s.players[p.0 as usize]
            .mana_pool
            .add(ManaType::Colorless, mana);
        let source = s.find_on_battlefield_named(p, "Horn").unwrap();
        activate(
            &s,
            p,
            source,
            0,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    let free = |s: &GameState, target| blow(s, P0, target, 0).is_ok();
    // Yours is free, once; what it is afterwards doesn't matter.
    let once = blow(&s, P0, cub, 0).unwrap();
    assert!(!free(&once, lions), "the second");
    let mut taken = resolve_stack(&once);
    taken.object_mut(cub).unwrap().controller = P1;
    assert!(!free(&taken, lions), "it was yours then");
    let dead = resolve_stack(&once);
    let kill = dead.find_in_hand_named(P0, "Kill").unwrap();
    let on = vec![Target::Object(cub)];
    let dead = resolve_top(&cast_from(&dead, P0, kill, on, Payment::default()).unwrap());
    assert!(!free(&dead, lions), "it was a creature then");
    // An opponent's doesn't count, whatever becomes of it.
    assert!(!free(&s, giant));
    let at_theirs = blow(&s, P0, giant, 2).unwrap();
    assert!(free(&at_theirs, cub));
    let mut won = resolve_stack(&at_theirs);
    won.object_mut(giant).unwrap().controller = P0;
    assert!(free(&won, cub), "it wasn't yours then");
    // Nor does one given a new target.
    let shunt = at_theirs.find_on_battlefield_named(P0, "Shunt").unwrap();
    let on = vec![Target::Object(at_theirs.stack[0].ability_id.unwrap())];
    let shunted = activate(&at_theirs, P0, shunt, 0, on, Payment::from_pool()).unwrap();
    let shunted = choose_targets(&resolve_top(&shunted), P0, vec![Target::Object(cub)]);
    assert!(
        free(&shunted, lions),
        "it was activated with another target"
    );
    // Only on your turn, and only what you activate.
    let passed = act(&s, GameAction::pass(P0));
    assert!(blow(&passed, P1, cub, 0).is_err());
    let next = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P0));
    assert!(!free(&next, cub), "not your turn");
}

/// Rules 202.3 / 202.3e / 702.16b: "protection from each mana value among
/// artifacts you control": the mana values there are now; a spell's X is
/// the number chosen, a permanent's is 0.
#[test]
fn the_same_mana_value_as_an_object() {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    let warden = CardDefinition::creature(
        OracleId::new("test-warden"),
        "Test Warden",
        "{3}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).same_mana_value_as(artifacts()),
    ));
    let zap = |cost: &str| {
        CardDefinition::instant(OracleId::new("test-zap"), "Test Zap", cost)
            .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
    };
    let targetable = |artifact: &str, spell: &str, x: u32| {
        let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", artifact);
        let s = Scenario::new()
            .permanent(P0, warden.clone())
            .permanent(P0, relic)
            .card_in_hand(P0, zap(spell))
            .mana(P0, ManaType::Colorless, 9)
            .build();
        let card = s.find_in_hand_named(P0, "Test Zap").unwrap();
        let warden = s
            .permanents()
            .find(|o| o.card.name == "Test Warden")
            .unwrap();
        let cast = GameAction::cast(P0, card)
            .targets(vec![Target::Object(warden.id)])
            .payment(Payment::from_pool())
            .x(x)
            .build();
        apply(&s, cast, &ApplyFlags::NONE).is_ok()
    };
    assert!(!targetable("{2}", "{2}", 0));
    assert!(targetable("{2}", "{1}", 0));
    assert!(targetable("{2}", "{3}", 0), "it isn't an artifact itself");
    assert!(!targetable("{2}", "{X}{1}", 1));
    assert!(targetable("{2}", "{X}{1}", 2));
    assert!(!targetable("{X}{1}", "{1}", 0));
}

/// Rules 702.11d-e: what looks for a creature or card with hexproof finds
/// one with "hexproof from [quality]", on the battlefield and in a library.
#[test]
fn hexproof_from_a_quality_is_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_GRACE, GRIZZLY_BEARS])
        .library(P0, &[KNIGHT_OF_GRACE, GRIZZLY_BEARS])
        .build();
    let hexproof = |f: ObjectFilter| {
        s.objects_matching(&f.with_keyword(Keyword::Hexproof), P0, None)
            .into_iter()
            .map(|id| s.object(id).unwrap().card.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(hexproof(ObjectFilter::creature()), ["Knight of Grace"]);
    let library = ObjectFilter::in_zone(FilterZone::Library);
    assert_eq!(hexproof(library), ["Knight of Grace"]);
    // And counting keyword abilities found among creatures finds it.
    let count = CardDefinition::instant(OracleId::new("test-count"), "Count", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature()),
                what: Aggregate::KeywordsAmong(vec![Keyword::Hexproof, Keyword::Flying]),
            },
        },
    );
    let s = Scenario::new().card_in_hand(P0, count).add_to(&s);
    let card = s.find_in_hand_named(P0, "Count").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 905.2 / 607.2n: an ability that refers only to the draft does
/// nothing in the game, but a creature that has one isn't "with no
/// abilities".
#[test]
fn rule_905_2_a_draft_ability_is_an_ability() {
    let drafted =
        CardDefinition::creature(OracleId::new("test-drafted"), "Drafted", "{1}", &[], 1, 1)
            .with_ability(Ability::Static(StaticAbility::RefersToTheDraft));
    let census = CardDefinition::instant(OracleId::new("test-census"), "Census", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().with_no_abilities()),
                what: Aggregate::Count,
            },
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, drafted)
        .card_in_hand(P0, census)
        .build();
    let card = s.find_in_hand_named(P0, "Census").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    // Only the Grizzly Bears.
    assert_eq!(s.player(P0).life, 20 + 1);
}

/// Rule 106.7: "that could produce {C}": whatever one of its mana abilities
/// would add, tapped or not.
#[test]
fn a_filter_for_what_could_produce_a_type_of_mana() {
    let both = CardDefinition::land(OracleId::new("test-both"), "Both")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::tap_for_mana(ManaType::Red));
    let s = Scenario::new()
        .permanent(P0, both)
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .build();
    let both = s.find_on_battlefield_named(P0, "Both").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let could = |s: &GameState, id, mana| {
        s.objects_matching(&ObjectFilter::permanent().could_produce(mana), P0, None)
            .contains(&id)
    };
    assert!(could(&s, both, ManaType::Colorless));
    assert!(could(&s, both, ManaType::Red));
    assert!(!could(&s, forest, ManaType::Colorless));
    assert!(could(&s, forest, ManaType::Green));
    assert!(!could(&s, cub, ManaType::Green));
    let tapped = activate(&s, P0, both, 0, vec![], Payment::default()).unwrap();
    assert!(could(&tapped, both, ManaType::Colorless));
}

/// Rules 202.1, 202.3: "with mana cost {0} or {1}" is the mana cost itself:
/// not {R}, {X} or no mana cost, whatever their mana value.
#[test]
fn a_filter_for_an_exact_mana_cost() {
    let artifact =
        |name: &str, cost: &str| CardDefinition::artifact(OracleId::new(name), name, cost);
    let filter = ObjectFilter::permanent().mana_cost_among(&["{0}", "{1}"]);
    let costs = ["{0}", "{1}", "{2}", "{R}", "{X}"];
    let mut scenario = Scenario::new().battlefield(P0, &[FOREST]);
    for cost in costs {
        scenario = scenario.permanent(P0, artifact(cost, cost));
    }
    let s = scenario.build();
    let matching: Vec<&str> = costs
        .into_iter()
        .filter(|cost| {
            let id = s.find_on_battlefield_named(P0, cost).unwrap();
            s.objects_matching(&filter, P0, None).contains(&id)
        })
        .collect();
    assert_eq!(matching, ["{0}", "{1}"]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.objects_matching(&filter, P0, None).contains(&forest));
}

/// "When this creature dies, return any number of Aura cards that were
/// attached to it from your graveyard to your hand."
fn mourned() -> CardDefinition {
    creature("mourned", &[], 2, 2).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_graveyard().you_own().was_attached_to(
                    ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering)),
                ),
            )),
        )
        .with_text("When this creature dies, return the Aura cards that were attached to it."),
    )
}

fn test_aura(id: &str) -> CardDefinition {
    CardDefinition::aura(OracleId::new(id), id, "{1}", ObjectFilter::creature())
}

/// `effect`, for `{0}`, on these targets, and everything it leads to.
fn after(s: &GameState, effect: Effect, targets: &[ObjectId]) -> GameState {
    let spell = CardDefinition::instant(OracleId::new("test-now"), "Now", "{0}").spell(
        targets
            .iter()
            .map(|_| TargetSpec::object(ObjectFilter::permanent()).separate_word())
            .collect(),
        effect,
    );
    let s = Scenario::new().card_in_hand(P0, spell).add_to(s);
    let card = s.find_in_hand_named(P0, "Now").unwrap();
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    resolve_stack(&cast_from(&s, P0, card, targets, Payment::default()).unwrap())
}

/// Attaches `what` to `to` as a scenario would.
fn attached_by_name(s: &GameState, what: &[(PlayerId, &str)], to: ObjectId) -> GameState {
    let mut s = s.clone();
    for (player, what) in what {
        let id = s
            .permanents()
            .find(|o| o.controller == *player && o.card.name == *what)
            .unwrap()
            .id;
        s.object_mut(id).unwrap().attached_to = Some(to);
    }
    s
}

/// Rules 400.7f / 603.10a: an ability that triggered on a creature dying
/// finds the Aura cards that were attached to it, put into the graveyard for
/// being attached to nothing or at the same time as the creature, and only
/// those: not an Aura of another creature, one destroyed before the creature
/// was, an Equipment, or a card there already.
#[test]
fn aura_cards_that_were_attached_to_it() {
    let s = Scenario::new()
        .permanent(P0, mourned())
        .permanent(P0, creature("other", &[], 1, 1))
        .permanent(P0, test_aura("first"))
        .permanent(P0, test_aura("second"))
        .permanent(P0, test_aura("elsewhere"))
        .permanent(P1, test_aura("theirs"))
        .permanent(
            P0,
            CardDefinition::equipment(OracleId::new("sword"), "sword", "{1}", "{1}"),
        )
        .card_in_graveyard(P0, test_aura("before"))
        .build();
    let host = named(&s, P0, "mourned");
    let s = attached_by_name(
        &s,
        &[(P0, "first"), (P0, "second"), (P1, "theirs"), (P0, "sword")],
        host,
    );
    let s = attached_by_name(&s, &[(P0, "elsewhere")], named(&s, P0, "other"));
    let hand = |s: &GameState| {
        let mut names: Vec<String> = s
            .player(P0)
            .hand
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect();
        names.sort();
        names
    };
    let destroy = |i| Effect::Destroy(Objects::Target(i));
    let g = after(&s, destroy(0), &[host]);
    assert_eq!(hand(&g), ["first", "second"], "state-based actions");
    assert_eq!(g.player(P1).graveyard.len(), 1, "not yours");
    let g = after(
        &s,
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
        &[],
    );
    assert_eq!(hand(&g), ["first", "second"], "all at once");
    let g = after(
        &s,
        Effect::seq(vec![destroy(0), destroy(1)]),
        &[named(&s, P0, "first"), host],
    );
    assert_eq!(hand(&g), ["second"], "the first was gone already");
}

/// Rules 201.5a / 608.2h: a count of what's attached to a creature "other
/// than [this Aura]", in an ability the Aura gives it, once the creature has
/// left: what was attached then, but for that very Aura.
#[test]
fn attachments_as_it_left_other_than_the_granting_aura() {
    let friend = |id: &str| {
        test_aura(id).with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::dies(ObjectFilter::attached_self()),
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::AttachedWhenItLeft(
                                ObjectFilter::permanent()
                                    .except(ObjectFilter::permanent().granting_source()),
                            ),
                        },
                    },
                )
                .with_text("When this creature dies, you gain that much life."),
            ),
        }))
    };
    let s = Scenario::new()
        .permanent(P0, creature("host", &[], 2, 2))
        .permanent(P0, friend("one"))
        .permanent(P0, test_aura("two"))
        .permanent(P0, test_aura("three"))
        .build();
    let host = named(&s, P0, "host");
    let s = attached_by_name(&s, &[(P0, "one"), (P0, "two"), (P0, "three")], host);
    let g = after(&s, Effect::Destroy(Objects::Target(0)), &[host]);
    assert_eq!(g.player(P0).life, 22);
    let all = Effect::Destroy(Objects::Matching(ObjectFilter::permanent()));
    assert_eq!(after(&s, all, &[]).player(P0).life, 22, "all at once");
}

/// Rules 208.4b / 603.10a: "whenever a creature with power greater than its
/// base power dies" and "equal to its base power" of one that died: as it
/// last existed, whatever set the base power, and as it was before the
/// effect of a permanent leaving with it stopped.
#[test]
fn base_power_as_it_last_existed() {
    let watcher = CardDefinition::artifact(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().power_above_base()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::BasePower,
                    },
                },
            )
            .with_text("Whenever one dies, you gain life equal to its base power."),
        );
    let giants = CardDefinition::enchantment(OracleId::new("test-giants"), "Giants", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                set_base_pt: Some((5, 5)),
                ..Default::default()
            },
        }));
    let s = |giants: Option<CardDefinition>, counters: u32| {
        let mut b = Scenario::new()
            .permanent(P0, watcher.clone())
            .battlefield(P0, &[BEAR_CUB]);
        if let Some(g) = giants {
            b = b.permanent(P0, g);
        }
        let mut s = b.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        s.object_mut(bear)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, counters);
        s
    };
    let life = |s: GameState, everything: bool| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let g = if everything {
            let all = Objects::Matching(ObjectFilter::permanent());
            after(&s, Effect::Destroy(all), &[])
        } else {
            after(&s, Effect::Destroy(Objects::Target(0)), &[bear])
        };
        g.player(P0).life - 20
    };
    assert_eq!(life(s(None, 0), false), 0, "a 2/2");
    assert_eq!(life(s(None, 1), false), 2, "its counter isn't in it");
    assert_eq!(life(s(Some(giants.clone()), 0), false), 0, "a 5/5");
    assert_eq!(life(s(Some(giants.clone()), 1), false), 5);
    assert_eq!(life(s(Some(giants), 1), true), 5, "with what set it");
}

/// Rule 408.1: a filter for the command zone finds the objects there, and
/// nothing in another zone; a spell cast from hand wasn't cast from it.
#[test]
fn objects_in_the_command_zone() {
    let maker = CardDefinition::sorcery(OracleId::new("test-emblem"), "Emblem Maker", "{0}").spell(
        vec![],
        Effect::CreateEmblem {
            player: PlayerRef::Controller,
            abilities: vec![Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().cast_from(FilterZone::Command)),
                vec![],
                Effect::gain_life(1),
            )],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, maker)
        .hand(P0, &[ORNITHOPTER])
        .battlefield(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Emblem Maker").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let found = s.objects_matching(&ObjectFilter::in_zone(FilterZone::Command), P0, None);
    assert_eq!(found.len(), 1);
    assert_eq!(s.object(found[0]).unwrap().zone, Zone::Command);
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "cast from hand");
}

/// Rules 613.4b / 208.4b: base power and toughness are what the card or an
/// effect that sets them gives, counters and "+N/+N" aside.
#[test]
fn base_power_and_toughness_ignore_counters_and_bonuses() {
    let one_one =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &["Citizen"], 1, 1);
    let shrink = CardDefinition::sorcery(OracleId::new("test-shrink"), "Shrink", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::set_base_power_toughness(
            Objects::Target(0),
            Amount::Fixed(1),
            Amount::Fixed(1),
            true,
        ),
    );
    let s = Scenario::new()
        .permanent(P0, one_one("Citizen"))
        .counters(
            P0,
            &OracleId::new("Citizen"),
            CounterKind::PlusOnePlusOne,
            2,
        )
        .battlefield(P0, &[BEAR_CUB, GLORIOUS_ANTHEM])
        .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, shrink)
        .build();
    let ones = ObjectFilter::creature().base_power_toughness(1, 1);
    let found = |s: &GameState| -> Vec<String> {
        let ids = s.objects_matching(&ones, P0, None);
        ids.into_iter().map(|id| face_name(s, id)).collect()
    };
    assert_eq!(found(&s), ["Citizen"]);
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let card = s.find_in_hand_named(P0, "Shrink").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, giant, Payment::default()).unwrap());
    assert_eq!(found(&s), ["Citizen", "Hill Giant"]);
}

/// Rules 208.4b / 603.10a: likewise "equal to its base toughness".
#[test]
fn base_toughness_as_it_last_existed() {
    let watcher = CardDefinition::artifact(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::BaseToughness,
                    },
                },
            )
            .with_text("Whenever one dies, you gain life equal to its base toughness."),
        );
    let giants = CardDefinition::enchantment(OracleId::new("test-giants"), "Giants", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                set_base_pt: Some((5, 5)),
                ..Default::default()
            },
        }));
    let s = |giants: Option<CardDefinition>, counters: u32| {
        let mut b = Scenario::new()
            .permanent(P0, watcher.clone())
            .battlefield(P0, &[BEAR_CUB]);
        if let Some(g) = giants {
            b = b.permanent(P0, g);
        }
        let mut s = b.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        s.object_mut(bear)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, counters);
        s
    };
    let life = |s: GameState, everything: bool| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let g = if everything {
            let all = Objects::Matching(ObjectFilter::permanent());
            after(&s, Effect::Destroy(all), &[])
        } else {
            after(&s, Effect::Destroy(Objects::Target(0)), &[bear])
        };
        g.player(P0).life - 20
    };
    assert_eq!(life(s(None, 0), false), 2, "a 2/2");
    assert_eq!(life(s(None, 1), false), 2, "its counter isn't in it");
    assert_eq!(life(s(Some(giants.clone()), 0), false), 5, "a 5/5");
    assert_eq!(life(s(Some(giants.clone()), 1), false), 5);
    assert_eq!(life(s(Some(giants), 1), true), 5, "with what set it");
}

/// Rule 702.11e: "Any effect that looks for a card with hexproof will find a
/// card with a 'hexproof from [quality]' ability."
#[test]
fn rule_702_11e_looking_for_hexproof_finds_hexproof_from_a_quality() {
    let knight = || {
        CardDefinition::creature(OracleId::new("test-warded"), "Warded", "{0}", &[], 1, 1)
            .with_ability(Ability::HexproofFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
            ))
    };
    let s = Scenario::new()
        .permanent(P0, knight())
        .card_in_graveyard(P0, knight())
        .build();
    let hexproof = |f: ObjectFilter| {
        s.objects_matching(&f.with_keyword(Keyword::Hexproof), P0, None)
            .len()
    };
    assert_eq!(hexproof(ObjectFilter::creature()), 1);
    assert_eq!(hexproof(ObjectFilter::card_in_graveyard()), 1);
}
