//! Counters (rule 122): counters don't follow an object to a new zone
//! (122.2), a maximum number of counters (122.4, Rasputin Dreamweaver),
//! moving counters (122.5, Spike Cannibal), "the Nth counter" (122.7,
//! Shang-Chi), "put its counters on" (122.8, Star Pupil), shield counters
//! (122.1c), hone counters (122.1j), modified permanents (700.9), and
//! removing counters (122.1): of any kinds or from among permanents as a
//! cost, any number of them, all of them, "when you do", and the total on
//! an object. Also counters of several kinds put or moved together (122.5,
//! 122.6).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

/// Rules 122.2 / 400.7: counters aren't kept when the object changes
/// zones: a creature with two +1/+1 counters flickered returns without them.
#[test]
fn counters_cease_to_exist_when_the_object_changes_zones() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[CLOUDSHIFT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(4));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    );

    let s = resolve_top(&s);

    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(s.power(back), Some(2));
}

/// "Return target artifact or creature card from your graveyard to the
/// battlefield. If a creature enters this way, it enters with an additional
/// +1/+1 counter on it."
fn returner() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-returner"), "Test Returner", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Artifact, CardType::Creature]),
        )],
        Effect::seq(vec![
            Effect::EntersWithCounters {
                what: Objects::Target(0),
                filter: ObjectFilter::creature(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    )
}

/// Casts the returner at `card` in P0's graveyard, with `battlefield` on
/// P0's side; the returned permanent.
fn return_with(battlefield: &[OracleId], card: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, battlefield)
        .card_in_hand(P0, returner())
        .graveyard(P0, std::slice::from_ref(card))
        .build();
    let spell = s.player(P0).hand[0];
    let target = s.find_in_graveyard(P0, card).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(target)],
            Payment::default(),
        )
        .unwrap(),
    );
    let back = s.find_on_battlefield(P0, card).unwrap();
    (s, back)
}

/// Rules 614.1c / 614.12 / 122.6a: counters a resolving effect gives "if a
/// creature enters this way" are judged on the permanent as it would exist
/// on the battlefield: a creature card gets one, a noncreature artifact
/// doesn't, unless an effect already on the battlefield makes it a creature
/// (March of the Machines; Recommission's ruling).
#[test]
fn enters_with_counters_only_if_it_enters_as_a_creature() {
    let plus = CounterKind::PlusOnePlusOne;
    let (s, bear) = return_with(&[], &BEAR_CUB);
    assert_eq!(s.object(bear).unwrap().counter(&plus), 1);
    assert_eq!(s.power(bear), Some(3));
    let (s, ring) = return_with(&[], &SOL_RING);
    assert_eq!(s.object(ring).unwrap().counter(&plus), 0);
    let (s, ring) = return_with(&[MARCH_OF_THE_MACHINES], &SOL_RING);
    assert_eq!(s.object(ring).unwrap().counter(&plus), 1);
    assert!(s.pending.is_none());
}

/// Ichormoon Gauntlet's trigger on `bear` after casting Shock at the
/// opponent, ready to resolve.
fn gauntlet_trigger_on(s: &GameState, bear: ObjectId) -> GameState {
    let s = cast(
        s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    choose_targets(&s, P0, vec![Target::Object(bear)])
}

/// Rules 122.6 / 608.2d: "choose a counter on target permanent. Put an
/// additional counter of that kind on that permanent": the kind is chosen
/// among those it has as the ability resolves (labelled for a client);
/// with one kind there's nothing to choose, and with none nothing happens.
#[test]
fn another_counter_of_a_chosen_kind() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[ICHORMOON_GAUNTLET, BEAR_CUB])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
    };
    let oil = CounterKind::Named("oil".into());
    let s = base()
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, oil.clone(), 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&gauntlet_trigger_on(&s, bear));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CounterKind {
            object, options, ..
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("a counter kind to choose: {:?}", s.pending);
    };
    assert_eq!(object, bear);
    assert_eq!(options.len(), 2);
    let labels = queries::choice_labels(&s);
    let i = labels.iter().position(|l| l == "oil").unwrap();
    assert_eq!(options[i], oil);
    let s = option(&s, P0, i);
    assert_eq!(s.object(bear).unwrap().counter(&oil), 3);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );

    // One kind: no choice.
    let s = base().counters(P0, &BEAR_CUB, oil.clone(), 1).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&gauntlet_trigger_on(&s, bear));
    assert!(s.pending.is_none());
    assert_eq!(s.object(bear).unwrap().counter(&oil), 2);

    // No counter: nothing happens.
    let s = base().build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&gauntlet_trigger_on(&s, bear));
    assert!(s.pending.is_none());
    assert!(s.object(bear).unwrap().counters.is_empty());
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn a_dying_creature_puts_the_counters_it_had_on_another() {
    // Rule 122.8: Star Pupil's counters as it last existed.
    let s = Scenario::new()
        .battlefield(P0, &[STAR_PUPIL, BEAR_CUB, MOUNTAIN])
        .counters(P0, &STAR_PUPIL, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let pupil = s.find_on_battlefield(P0, &STAR_PUPIL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pupil)],
        Payment::tap(&mountain),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);

    let s = resolve_top(&s);

    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
}

#[test]
fn moving_counters_onto_the_object_they_are_on_moves_nothing() {
    // Rule 122.5: Spike Cannibal takes every +1/+1 counter, but its own
    // can't move from itself onto itself, so it keeps it.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[SPIKE_CANNIBAL])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &SPIKE_CANNIBAL, vec![], Payment::tap(&swamps));

    let s = resolve_all(&s);

    let spike = s.find_on_battlefield(P0, &SPIKE_CANNIBAL).unwrap();
    assert_eq!(
        s.object(spike)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    for p in [P0, P1] {
        let bear = s.find_on_battlefield(p, &BEAR_CUB).unwrap();
        assert_eq!(
            s.object(bear)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            0
        );
    }
}

/// Rule 122.6: "for each kind of counter on target permanent or player,
/// give that permanent or player another counter of that kind" (Powerful
/// Broker): one more of each kind, none of a kind it doesn't have; a
/// player's poison counters.
#[test]
fn another_counter_of_each_kind_on_a_permanent_or_player() {
    let s = Scenario::new()
        .battlefield(P0, &[POWERFUL_BROKER, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::shield(), 1)
        .build();
    let broker = s.find_on_battlefield(P0, &POWERFUL_BROKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, broker, "For each kind of counter");
    let give = |s: &GameState, target: Target| {
        resolve_top(&activate(s, P0, broker, index, vec![target], Payment::default()).unwrap())
    };
    let after = give(&s, Target::Object(bear));
    let bear_now = after.object(bear).unwrap();
    assert_eq!(bear_now.counter(&CounterKind::PlusOnePlusOne), 3);
    assert_eq!(bear_now.counter(&CounterKind::shield()), 2);
    assert_eq!(bear_now.counter(&CounterKind::MinusOneMinusOne), 0);

    let mut poisoned = s.clone();
    poisoned.player_mut(P1).set_poison(2);
    let after = give(&poisoned, Target::Player(P1));
    assert_eq!(after.player(P1).poison(), 3);
    let after = give(&s, Target::Player(P1));
    assert_eq!(after.player(P1).poison(), 0, "no counter of any kind");
}

#[test]
fn the_nth_counter_trigger_fires_once_when_the_count_reaches_n() {
    // Rule 122.7: from nine to eleven counters, "the tenth" triggers once.
    let s = Scenario::new()
        .battlefield(P0, &[SHANG_CHI_AND_THE_TEN_RINGS, ISLAND, ISLAND, ISLAND])
        .counters(
            P0,
            &SHANG_CHI_AND_THE_TEN_RINGS,
            CounterKind::PlusOnePlusOne,
            9,
        )
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST; 10])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands));

    let s = resolve_all(&s);

    assert_eq!(s.player(P0).life, 25, "gained 5 life once");
    assert_eq!(s.player(P0).hand.len(), 7, "2 + 5 cards");
}

fn rasputin(counters: u32, tapped: bool) -> GameState {
    let sc = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .library(P0, &[FOREST]);
    let sc = if tapped {
        sc.battlefield_tapped(P0, &[RASPUTIN_DREAMWEAVER])
    } else {
        sc.battlefield(P0, &[RASPUTIN_DREAMWEAVER])
    };
    let s = sc
        .counters(
            P0,
            &RASPUTIN_DREAMWEAVER,
            CounterKind::Named("dream".into()),
            counters,
        )
        .build();
    advance_until(&s, |s| s.turn.step == Step::Draw)
}

fn dreams(s: &GameState) -> u32 {
    let r = s.find_on_battlefield(P0, &RASPUTIN_DREAMWEAVER).unwrap();
    s.object(r)
        .unwrap()
        .counter(&CounterKind::Named("dream".into()))
}

#[test]
fn a_permanent_keeps_no_more_counters_than_its_maximum() {
    // Rules 122.4 / 704.5r: an eighth dream counter is removed.
    assert_eq!(dreams(&rasputin(7, false)), 7);
    assert_eq!(dreams(&rasputin(5, false)), 6);
}

#[test]
fn a_permanent_that_started_the_turn_tapped_gets_no_counter() {
    assert_eq!(dreams(&rasputin(5, true)), 5);
}

#[test]
fn keyword_counters_grant_their_keyword_with_the_counters_timestamp() {
    // Rule 122.1b: a flying counter gives the creature flying (layer 6).
    // Rule 613.7c: counters get a timestamp as they're put on, and the
    // counters of a kind already there share the new one. Witness
    // Protection (attached after the first counter) removes the flying the
    // counter gave; Spontaneous Flight's new counter is later still, so
    // flying comes back, from both counters.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::Named("flying".into()), 1)
        .hand(P0, &[SPONTANEOUS_FLIGHT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::Named("flying".into()), 1)
        .attached(P1, &WITNESS_PROTECTION, P0, &BEAR_CUB)
        .hand(P0, &[SPONTANEOUS_FLIGHT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Flying), "lost all abilities");
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPONTANEOUS_FLIGHT,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    ));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("flying".into())),
        2
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert_eq!(s.power(bear), Some(3), "1/1 base, +2/+2");
}

fn zero() -> Cost {
    Cost::Mana(ManaCost::parse("{0}").unwrap())
}

fn named(name: &str) -> CounterKind {
    CounterKind::Named(name.into())
}

/// "{0}, Remove [N] counter(s) from this creature: [effect]" (any kinds).
fn remover(count: u32, effect: Effect) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-remover"),
        "Test Remover",
        "{1}",
        &[],
        1,
        5,
    )
    .with_ability(Ability::activated(
        vec![
            zero(),
            Cost::remove_counters_from(ObjectFilter::attached_self(), None, count as i32),
        ],
        vec![],
        effect,
    ))
}

/// Rule 603.12: "put a +1/+1 counter on each creature you control. When you
/// do, ...": the reflexive ability triggers only if counters were put
/// (`Amount::LastCount` is how many).
#[test]
fn when_you_do_after_putting_counters() {
    let banner = CardDefinition::artifact(OracleId::new("test-banner"), "Banner", "{0}")
        .with_ability(Ability::activated(
            vec![zero()],
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::creature().you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                }
                .named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Fixed(2),
                        }),
                    },
                ),
            ]),
        ));
    let run = |creatures: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, banner.clone())
            .battlefield(P0, creatures)
            .build();
        let banner = s.find_on_battlefield_named(P0, "Banner").unwrap();
        let s = resolve_top(&activate(&s, P0, banner, 0, vec![], Payment::default()).unwrap());
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(run(&[BEAR_CUB, SAVANNAH_LIONS]).player(P0).life, 22);
    assert_eq!(run(&[]).player(P0).life, 20, "no counters were put");
}

/// Rule 608.2h: "put X +1/+1 counters on each creature you control, where
/// X is this creature's power": X is determined once, so a creature after
/// this one gets as many as it did, not more.
#[test]
fn counters_on_each_object_are_determined_once() {
    let grower = CardDefinition::creature(OracleId::new("grower"), "Grower", "{1}", &[], 2, 2)
        .with_ability(Ability::activated(
            vec![zero()],
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        ));
    let s = Scenario::new()
        .permanent(P0, grower)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let grower = s.find_on_battlefield(P0, &OracleId::new("grower")).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, grower, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(grower), Some(4));
    assert_eq!(s.power(bear), Some(4), "two counters, not four");
}

fn removing(counters: Vec<(ObjectId, CounterKind, u32)>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(counters)],
        ..Payment::default()
    }
}

/// Rule 122.1: "remove two counters from this creature" is paid with any
/// kinds of counters, named in the payment; too few, or counters it
/// doesn't have, can't pay it.
#[test]
fn remove_counters_of_any_kind_as_a_cost() {
    let s = Scenario::new()
        .permanent(P0, remover(2, Effect::gain_life(3)))
        .counters(
            P0,
            &OracleId::new("test-remover"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &OracleId::new("test-remover"), named("stun"), 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Remover").unwrap();
    assert!(activate(&s, P0, me, 0, vec![], Payment::default()).is_err());
    assert!(
        activate(
            &s,
            P0,
            me,
            0,
            vec![],
            removing(vec![(me, CounterKind::PlusOnePlusOne, 2)])
        )
        .is_err(),
        "it has only one +1/+1 counter"
    );
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![],
        removing(vec![
            (me, CounterKind::PlusOnePlusOne, 1),
            (me, named("stun"), 1),
        ]),
    )
    .unwrap();
    assert!(s.object(me).unwrap().counters.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 122.1: "remove two +1/+1 counters from among artifacts you
/// control": from one or several of them.
#[test]
fn remove_counters_from_among_permanents_you_control_as_a_cost() {
    let relic = |id: &str| CardDefinition::artifact(OracleId::new(id), id, "{1}");
    let spider = CardDefinition::artifact(OracleId::new("test-spider"), "Test Spider", "{3}")
        .with_ability(Ability::activated(
            vec![
                zero(),
                Cost::remove_counters_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                    CounterKind::PlusOnePlusOne,
                    2,
                ),
            ],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, spider)
        .permanent(P0, relic("relic-a"))
        .permanent(P0, relic("relic-b"))
        .permanent(P1, relic("relic-c"))
        .counters(
            P0,
            &OracleId::new("relic-a"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(
            P0,
            &OracleId::new("relic-b"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(
            P1,
            &OracleId::new("relic-c"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &OracleId::new("relic-b"), named("charge"), 1)
        .build();
    let spider = s.find_on_battlefield_named(P0, "Test Spider").unwrap();
    let a = s.find_on_battlefield_named(P0, "relic-a").unwrap();
    let b = s.find_on_battlefield_named(P0, "relic-b").unwrap();
    let c = s.find_on_battlefield_named(P1, "relic-c").unwrap();
    let plus = CounterKind::PlusOnePlusOne;
    assert!(
        activate(
            &s,
            P0,
            spider,
            0,
            vec![],
            removing(vec![(a, plus.clone(), 1), (c, plus.clone(), 1)])
        )
        .is_err(),
        "not an opponent's artifact"
    );
    assert!(
        activate(
            &s,
            P0,
            spider,
            0,
            vec![],
            removing(vec![(a, plus.clone(), 1), (b, named("charge"), 1)])
        )
        .is_err(),
        "only +1/+1 counters"
    );
    let s = activate(
        &s,
        P0,
        spider,
        0,
        vec![],
        removing(vec![(a, plus.clone(), 1), (b, plus.clone(), 1)]),
    )
    .unwrap();
    assert_eq!(s.object(a).unwrap().counter(&plus), 0);
    assert_eq!(s.object(b).unwrap().counter(&plus), 0);
    assert_eq!(s.object(b).unwrap().counter(&named("charge")), 1);
}

/// Rules 122.1 / 107.3a: "remove any number of +1/+1 counters from this:
/// [effect] that many": the number is announced like X.
#[test]
fn remove_any_number_of_counters_as_a_cost() {
    let ant = CardDefinition::creature(OracleId::new("test-ant"), "Test Ant", "{1}", &[], 1, 1)
        .with_ability(Ability::activated(
            vec![zero(), Cost::RemoveXCounters(CounterKind::PlusOnePlusOne)],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, ant)
        .counters(
            P0,
            &OracleId::new("test-ant"),
            CounterKind::PlusOnePlusOne,
            3,
        )
        .build();
    let ant = s.find_on_battlefield_named(P0, "Test Ant").unwrap();
    assert!(activate_x(&s, P0, ant, 0, vec![], Payment::default(), 4).is_err());
    let s = resolve_top(&activate_x(&s, P0, ant, 0, vec![], Payment::default(), 2).unwrap());
    assert_eq!(
        s.object(ant).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 122.1: "remove all counters from [it]"; how many is "that many".
#[test]
fn remove_all_counters() {
    let grasp = CardDefinition::instant(OracleId::new("test-grasp"), "Test Grasp", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::RemoveAllCounters(Objects::Target(0)).named("counters"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("counters"),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &BEAR_CUB, named("stun"), 1)
        .card_in_hand(P0, grasp)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Grasp").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().counters.is_empty());
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 122.1 / 107.3c / 602.2b: "Remove all [kind] counters from this:
/// ... for each [N] counters removed this way": the number removed is
/// fixed as it's activated, whatever X the action names; with none on it,
/// it can still be activated, removing none.
#[test]
fn remove_all_counters_of_a_kind_as_a_cost() {
    let hourglass = || {
        CardDefinition::artifact(OracleId::new("test-hourglass"), "Test Hourglass", "{0}")
            .with_ability(
                Ability::activated(
                    vec![Cost::RemoveXCounters(named("time"))],
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::DividedBy {
                            of: Box::new(Amount::X),
                            divisor: 5,
                            round_up: false,
                        },
                    },
                )
                .with_x_is(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("time")),
                }),
            )
    };
    let board = |n: u32| {
        let s = Scenario::new().permanent(P0, hourglass()).build();
        let id = s.find_on_battlefield_named(P0, "Test Hourglass").unwrap();
        let mut s = s;
        if n > 0 {
            s.object_mut(id).unwrap().counters.insert(named("time"), n);
        }
        (s, id)
    };
    let (s, id) = board(12);
    let s = activate_x(&s, P0, id, 0, vec![], Payment::default(), 3).unwrap();
    assert_eq!(
        s.object(id).unwrap().counter(&named("time")),
        0,
        "all of them"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "twelve removed: two fives");
    let (s, id) = board(0);
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 20);
    let (s, id) = board(12);
    let info = &queries::abilities(&s, id, None)[0];
    assert!(!info.has_x, "rule 107.3c: nobody announces this X");
}

/// Rules 107.3a / 602.2b: "remove one or more [kind] counters from this":
/// the number removed is X announced as it's activated, and it can't be 0.
#[test]
fn remove_one_or_more_counters_as_a_cost() {
    let card = CardDefinition::artifact(OracleId::new("test-flask"), "Test Flask", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveXCounters(named("charge"))],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            )
            .x_at_least(1),
        );
    let s = Scenario::new().permanent(P0, card).build();
    let id = s.find_on_battlefield_named(P0, "Test Flask").unwrap();
    let mut s = s;
    s.object_mut(id)
        .unwrap()
        .counters
        .insert(named("charge"), 3);
    assert!(
        activate_x(&s, P0, id, 0, vec![], Payment::default(), 0).is_err(),
        "X can't be 0"
    );
    assert!(activate_x(&s, P0, id, 0, vec![], Payment::default(), 4).is_err());
    let s = activate_x(&s, P0, id, 0, vec![], Payment::default(), 2).unwrap();
    assert_eq!(s.object(id).unwrap().counter(&named("charge")), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// "You may remove a counter from this creature. When you do, [effect]"
/// (rules 122.1, 603.12): the reflexive ability triggers only if a counter
/// was removed; with several kinds, the player chooses which (608.2d).
fn when_you_do() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-stalker"),
        "Test Stalker",
        "{1}",
        &[],
        5,
        5,
    )
    .with_ability(Ability::activated(
        vec![zero()],
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::RemoveCountersOfAnyKind {
                    from: Objects::This,
                    count: Amount::Fixed(1),
                }
                .named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::gain_life(5)),
                    },
                ),
            ])),
        },
    ))
}

#[test]
fn remove_a_counter_when_you_do() {
    let s = Scenario::new()
        .permanent(P0, when_you_do())
        .counters(
            P0,
            &OracleId::new("test-stalker"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &OracleId::new("test-stalker"), named("stun"), 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Stalker").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    let s = option(&s, P0, 1); // yes
    // Which kind: the options are the +1/+1 counter or the stun counter.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice of counters, got {:?}", s.pending);
    };
    assert_eq!(options.len(), 2, "exactly one counter, of either kind");
    let stun = options
        .iter()
        .position(|o| o == &vec![(named("stun"), 1)])
        .unwrap();
    let s = option(&s, P0, stun);
    assert_eq!(s.object(me).unwrap().counter(&named("stun")), 0);
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
}

#[test]
fn remove_a_counter_when_you_do_with_no_counter_to_remove() {
    let s = Scenario::new().permanent(P0, when_you_do()).build();
    let me = s.find_on_battlefield_named(P0, "Test Stalker").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    // Rule 608.2d: the impossible option isn't offered.
    assert!(s.pending.is_none());
    assert!(
        s.stack.is_empty(),
        "nothing was removed, so nothing triggers"
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 122.1: "the number of counters on it", every kind together.
#[test]
fn total_counters_on_an_object() {
    let counter = CardDefinition::creature(
        OracleId::new("test-counter"),
        "Test Counter",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![zero()],
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::TotalCounters,
            },
        },
    ));
    let s = Scenario::new()
        .permanent(P0, counter)
        .counters(
            P0,
            &OracleId::new("test-counter"),
            CounterKind::PlusOnePlusOne,
            2,
        )
        .counters(P0, &OracleId::new("test-counter"), named("oil"), 3)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Counter").unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 25);
}

/// Rule 700.9: a permanent is modified if it has a counter on it, is
/// equipped, or is enchanted by an Aura its controller controls (not by an
/// opponent's Aura).
#[test]
fn modified_permanents() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SIEGE_WURM, AEROMUNCULUS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .attached(P0, &CELESTIAL_ARMOR, P0, &SAVANNAH_LIONS)
            .attached(P0, &UNTAMED_HUNGER, P0, &SIEGE_WURM)
            .attached(P1, &UNTAMED_HUNGER, P0, &AEROMUNCULUS)
    };
    let anthem =
        CardDefinition::enchantment(OracleId::new("test-modified"), "Anthem", "{W}").with_ability(
            Ability::anthem(ObjectFilter::creature().modified(true), 10, 0),
        );
    let without = base().build();
    let with = base().permanent(P0, anthem).build();
    let boosted = |card: &OracleId| {
        let a = without.find_on_battlefield(P0, card).unwrap();
        let b = with.find_on_battlefield(P0, card).unwrap();
        with.power(b).unwrap() - without.power(a).unwrap() == 10
    };
    assert!(boosted(&BEAR_CUB), "a counter");
    assert!(boosted(&SAVANNAH_LIONS), "equipped");
    assert!(boosted(&SIEGE_WURM), "enchanted by its controller's Aura");
    assert!(
        !boosted(&AEROMUNCULUS),
        "an opponent's Aura doesn't modify it"
    );
}

/// Rule 122.1c: shield counters replace a destruction by an effect with
/// removing one of them; they don't stop destruction by a state-based
/// action (lethal damage isn't "the result of an effect").
#[test]
fn shield_counters_replace_destruction_by_an_effect() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::Named("shield".into()), 2)
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).is_some(), "not destroyed");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("shield".into())),
        1
    );
}

/// Rules 122.1c / 615.12: a shield counter's prevention still removes the
/// counter when damage can't be prevented, and the damage is dealt.
#[test]
fn shield_counter_and_damage_that_cant_be_prevented() {
    let spell = CardDefinition::instant(OracleId::new("test-unpreventable"), "Burn", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            Effect::damage(1, 0),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_WURM])
        .counters(P0, &SIEGE_WURM, CounterKind::Named("shield".into()), 1)
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-unpreventable"),
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    let wurm = s.object(wurm).unwrap();
    assert_eq!(wurm.damage, 1);
    assert_eq!(wurm.counter(&CounterKind::Named("shield".into())), 0);
}

/// Rule 122.1j: each hone counter on an Equipment gives the creature it's
/// attached to +1/+0.
#[test]
fn hone_counters_on_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CELESTIAL_ARMOR, P0, &BEAR_CUB)
        .counters(P0, &CELESTIAL_ARMOR, CounterKind::Named("hone".into()), 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Bear Cub 2/2, Celestial Armor +2/+0, two hone counters +2/+0.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(2)));
}

/// Rules 122.1 / 113.1b: "Target opponent loses all counters. That player
/// can't get counters for as long as this creature remains on the
/// battlefield" (Suncleanser): a player's counters go, and an ability given
/// to the player stops new ones while the creature stays.
#[test]
fn a_player_loses_all_counters_and_cant_get_more() {
    let poison = || {
        CardDefinition::sorcery(OracleId::new("test-poison"), "Test Poison", "{0}")
            .spell(vec![], Effect::poison_counters(PlayerRef::EachOpponent, 2))
    };
    let cast_poison = |s: &GameState| {
        let s = Scenario::new().card_in_hand(P0, poison()).add_to(s);
        let card = s.find_in_hand_named(P0, "Test Poison").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = cast_poison(&Scenario::new().build());
    assert_eq!(s.player(P1).poison(), 2);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[SUNCLEANSER])
        .add_to(&s);
    let s = resolve_top(&cast(&s, P0, &SUNCLEANSER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).poison(), 0, "loses all counters");
    let s = cast_poison(&s);
    assert_eq!(s.player(P1).poison(), 0, "can't get counters");
}

/// Rules 122.1a / 613.4c: +X/+Y and -X/-Y counters other than +1/+1 and
/// -1/-1 add to power and toughness in layer 7c, each number separately.
#[test]
fn other_power_toughness_counters_modify_power_and_toughness() {
    assert_eq!(
        CounterKind::power_toughness(1, 0),
        CounterKind::Named("+1/+0".into())
    );
    assert_eq!(
        CounterKind::power_toughness(0, -2),
        CounterKind::Named("-0/-2".into())
    );
    assert_eq!(
        CounterKind::power_toughness(1, 1),
        CounterKind::PlusOnePlusOne
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::power_toughness(1, 0), 2)
        .counters(P0, &BEAR_CUB, CounterKind::power_toughness(0, -1), 1)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // 2/2, +2/+0, -0/-1, +1/+1; rule 122.3 annihilates only +1/+1 with
    // -1/-1 counters, so all stay.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert_eq!(s.object(bear).unwrap().counters.len(), 3);
}

/// Rules 122.1a / 704.5f: a -0/-2 counter (Spirit Shackle's) leaves a 2/2
/// with 0 toughness.
#[test]
fn a_minus_zero_minus_two_counter_kills_a_two_toughness_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &SPIRIT_SHACKLE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1, "the Shackle's trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Rule 603.2c: "whenever a +1/+1 counter is removed from this creature"
/// triggers once for each counter one event removes; "whenever one or more
/// are removed" once for the event.
#[test]
fn a_counter_removed_triggers_once_for_each_counter() {
    let card = CardDefinition::creature(
        OracleId::new("test-counter-shedder"),
        "Test Shedder",
        "{2}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(3),
            },
        )
        .with_text("Remove three +1/+1 counters from this creature."),
    )
    .with_ability(Ability::triggered(
        Trigger::a_counter_removed(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne),
        vec![],
        Effect::gain_life(1),
    ))
    .with_ability(Ability::triggered(
        Trigger::counters_removed(
            ObjectFilter::attached_self(),
            CounterKind::PlusOnePlusOne,
            false,
        ),
        vec![],
        Effect::gain_life(10),
    ));
    let id = card.oracle_id.clone().unwrap();
    let s = Scenario::new()
        .permanent(P0, card)
        .counters(P0, &id, CounterKind::PlusOnePlusOne, 5)
        .build();
    let shedder = s.find_on_battlefield_named(P0, "Test Shedder").unwrap();
    let s = activate(&s, P0, shedder, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        4,
        "three for 'a counter', one for 'one or more'"
    );
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 20 + 3 + 10);
}

/// Rules 122.6a / 614.1c: "return target permanent card ... to the
/// battlefield with a hexproof counter and an indestructible counter on it"
/// (Perennation): it enters with both kinds, and has both keywords
/// (122.1b).
#[test]
fn entering_with_several_kinds_of_counters() {
    let spell = CardDefinition::sorcery(OracleId::new("test-two-kinds"), "Two Kinds", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: false,
            counters: vec![
                (CounterKind::Named("hexproof".into()), Amount::Fixed(1)),
                (
                    CounterKind::Named("indestructible".into()),
                    Amount::Fixed(2),
                ),
            ],
            under: None,
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Two Kinds").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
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
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let o = s.object(bears).unwrap();
    assert_eq!(o.counter(&CounterKind::Named("hexproof".into())), 1);
    assert_eq!(o.counter(&CounterKind::Named("indestructible".into())), 2);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Rule 122.1: "three or more different kinds of counters among creatures
/// you control" (Hundred-Battle Veteran) counts kinds, not counters: two
/// +1/+1 counters on one creature and one on another are one kind; an
/// opponent's creature's counters don't count.
#[test]
fn different_kinds_of_counters_among_creatures() {
    let kinds = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::DistinctCounterKinds,
    };
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .counters(P1, &SERRA_ANGEL, CounterKind::shield(), 1)
        .build();
    assert_eq!(s.evaluate_amount(&kinds, P0, None), 2);
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, CounterKind::shield(), 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::finality(), 1)
        .build();
    assert_eq!(s.evaluate_amount(&kinds, P0, None), 3);
}

/// Rule 122.6a: "put it onto the battlefield with a +1/+1 counter on it"
/// gives the counter as the permanent enters, so an "enters" trigger looking
/// for a counter sees it.
#[test]
fn a_permanent_put_onto_the_battlefield_with_counters_enters_with_them() {
    let reanimate = CardDefinition::sorcery(
        OracleId::new("test-reanimate-with-counter"),
        "Reanimate With Counter",
        "{0}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with(Predicate::Type(vec![CardType::Creature]))
                .you_control(),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: false,
            counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            under: None,
            attached_to: None,
        },
    );
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-counter-entry-watcher"),
        "Counter Entry Watcher",
        "{0}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().with_any_counter()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text(
            "Whenever a creature with a counter on it enters under your control, you gain 1 life.",
        ),
    );
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .permanent(P0, watcher)
        .card_in_hand(P0, reanimate)
        .build();
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-reanimate-with-counter"),
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the watcher triggered");
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P0).life, 21, "it entered with the counter");
}

/// "Whenever you put one or more counters on a permanent or player, you
/// gain that much life" (rule 603.2c: once for each permanent or player,
/// with the total put on it).
fn counter_watcher(name: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMoreOnEach(EventFilter::new(EventKind::CountersPut).by(Who::You)),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ),
    )
}

/// "Each opponent gets N poison counters."
fn poison_spell(effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-poison"), "Test Poison", "{0}")
        .spell(vec![TargetSpec::player()], effect)
}

fn cast_poison_spell(s: &GameState, effect: Effect) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, poison_spell(effect))
        .add_to(s);
    let card = s.find_in_hand_named(P0, "Test Poison").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap())
}

/// Rules 122.6 / 122.1f: putting poison counters on a player is an event
/// about the player who put them ("whenever you put ... on a permanent or
/// player"): it triggers that player's ability once, for the number put,
/// and not an opponent's.
#[test]
fn poison_counters_put_on_a_player_trigger_the_one_who_put_them() {
    let s = Scenario::new()
        .permanent(P0, counter_watcher("Mine"))
        .permanent(P1, counter_watcher("Theirs"))
        .build();
    let s = cast_poison_spell(&s, Effect::poison_counters(PlayerRef::Target(0), 2));
    assert_eq!(s.player(P1).poison(), 2);
    assert_eq!(s.stack.len(), 1, "only the putter's ability triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "that much: two");
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 603.2c / 701.34a: a proliferate puts its counters at the same
/// time: counters of two kinds on one permanent are one occurrence (with
/// their total), the counter on a player another.
#[test]
fn one_or_more_counters_on_each_permanent_or_player_trigger_once_each() {
    let oil = CounterKind::Named("oil".into());
    let s = Scenario::new()
        .permanent(P0, counter_watcher("Mine"))
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, oil.clone(), 1)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mut s = s;
    s.player_mut(P1).set_poison(1);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub), Target::Player(P1)]);
    assert_eq!(s.object(cub).unwrap().counter(&oil), 2);
    assert_eq!(s.player(P1).poison(), 2);
    assert_eq!(
        s.stack.len(),
        2,
        "once for the Bear Cub, once for the player"
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.player(P0).life,
        23,
        "two for the Bear Cub, one for the player"
    );
}

/// Rules 702.164c / 122.6: the poison counters a creature's toxic gives
/// are put on the player by the creature's controller.
#[test]
fn toxic_poison_counters_are_put_by_the_creatures_controller() {
    let stinger = CardDefinition::creature(
        OracleId::new("test-stinger"),
        "Stinger",
        "{0}",
        &["Test"],
        1,
        1,
    )
    .with_ability(Ability::toxic(2));
    let s = Scenario::new()
        .permanent(P0, stinger)
        .permanent(P0, counter_watcher("Mine"))
        .build();
    let stinger = s.find_on_battlefield_named(P0, "Stinger").unwrap();
    let s = hit_unblocked(&s, stinger);
    assert_eq!(s.player(P1).poison(), 2);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 122.1f / 608.2h: "a number of poison counters equal to the
/// difference" is computed as it resolves, from the poison counters the
/// player has (`Amount::PoisonCounters`).
#[test]
fn a_number_of_poison_counters_computed_from_the_ones_a_player_has() {
    let mut s = Scenario::new().build();
    s.player_mut(P1).set_poison(4);
    let nine_minus = Amount::Minus(
        Box::new(Amount::Fixed(9)),
        Box::new(Amount::poison_counters(PlayerRef::Target(0))),
    );
    let s = cast_poison_spell(
        &s,
        Effect::poison_counters(PlayerRef::Target(0), nine_minus),
    );
    assert_eq!(s.player(P1).poison(), 9);
}

/// Rules 614.1a / 122.1f: "If you would get one or more poison counters,
/// instead you get one poison counter and you can't get additional poison
/// counters this turn": the number becomes one, and then that player can't
/// get more this turn, even once the permanent is gone (the effect it
/// created lasts the turn).
#[test]
fn a_replacement_that_sets_the_number_of_poison_counters() {
    let cure = CardDefinition::enchantment(OracleId::new("test-cure"), "Test Cure", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put_on_players(
                Some(CounterKind::poison()),
                Who::Any,
                Who::You,
            ),
            instead: Instead::Exactly {
                count: Amount::Fixed(1),
                then: Some(Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::cant_get_counters(Who::You, Some(CounterKind::poison())),
                ))),
            },
        }));
    let s = Scenario::new()
        .permanent(P1, cure)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = cast_poison_spell(&s, Effect::poison_counters(PlayerRef::Target(0), 3));
    assert_eq!(s.player(P1).poison(), 1, "one instead of three");
    let s = cast_poison_spell(&s, Effect::poison_counters(PlayerRef::Target(0), 1));
    assert_eq!(s.player(P1).poison(), 1, "no additional ones this turn");
    // Counters on permanents aren't affected.
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = run_put_counters(&s, cub);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// P0 puts two +1/+1 counters on `on`.
fn run_put_counters(s: &GameState, on: ObjectId) -> GameState {
    let spell = CardDefinition::sorcery(OracleId::new("test-grow"), "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        },
    );
    let s = Scenario::new().card_in_hand(P0, spell).add_to(s);
    let card = s.find_in_hand_named(P0, "Test Grow").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![Target::Object(on)], Payment::from_pool()).unwrap())
}

/// Rules 608.2h / 208.4b: "For each creature you control with power
/// greater than that creature's base power, put a number of +1/+1 counters
/// on that creature equal to the difference" (Sovereign Okinec Ahau): the
/// number for each creature, with it as "that creature", all computed
/// before any counter is put.
#[test]
fn counters_equal_to_each_creatures_power_above_its_base_power() {
    let that = |what| Amount::Quantity {
        of: Objects::Affected,
        what,
    };
    let spell = CardDefinition::sorcery(OracleId::new("test-ahau"), "Test Ahau", "{0}").spell(
        vec![],
        Effect::PutCounters {
            on: Objects::Matching(ObjectFilter::creature().you_control().power_above_base()),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Minus(
                Box::new(that(Quantity::Power)),
                Box::new(that(Quantity::BasePower)),
            ),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Ahau").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let counters = |s: &GameState, p, c: &OracleId| {
        s.object(s.find_on_battlefield(p, c).unwrap())
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(counters(&s, P0, &BEAR_CUB), 4, "2 above its base 2");
    assert_eq!(counters(&s, P0, &HILL_GIANT), 2, "1 above its base 3");
    assert_eq!(counters(&s, P0, &SAVANNAH_LIONS), 0);
    assert_eq!(counters(&s, P1, &GRIZZLY_BEARS), 1, "not yours");
}

/// Rule 122.1: "two or more counters among creatures you control" counts
/// every counter, of one kind or several, on one creature or several
/// (Backstreet Bruiser's ruling).
#[test]
fn counters_of_all_kinds_among_several_creatures_count_together() {
    let bruiser = |extra: &[(OracleId, CounterKind)]| {
        let mut b = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BACKSTREET_BRUISER, BEAR_CUB, GRIZZLY_BEARS]);
        for (card, kind) in extra {
            b = b.counters(P0, card, kind.clone(), 1);
        }
        let s = b.build();
        let id = s.find_on_battlefield(P0, &BACKSTREET_BRUISER).unwrap();
        try_attack_enlisting(&s, P0, &[id], &[], P1).is_err()
    };
    assert!(bruiser(&[]));
    assert!(
        bruiser(&[(BEAR_CUB, CounterKind::PlusOnePlusOne)]),
        "one counter"
    );
    assert!(!bruiser(&[
        (BEAR_CUB, CounterKind::PlusOnePlusOne),
        (GRIZZLY_BEARS, CounterKind::shield()),
    ]));
}

/// Rules 122.6 / 608.2d: "for each kind of counter on target permanent, put
/// another counter of that kind on it or remove one from it": the
/// controller chooses for each kind in turn.
#[test]
fn another_counter_or_remove_one_of_each_kind() {
    let puppet = CardDefinition::artifact(OracleId::new("test-puppet"), "Test Puppet", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::AnotherCounterOfEachKind {
                target: 0,
                or_remove: true,
            },
        ));
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .permanent(P0, puppet)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &HILL_GIANT, charge.clone(), 1)
        .build();
    let puppet = s.find_on_battlefield_named(P0, "Test Puppet").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            puppet,
            0,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    // +1/+1 counters first: put another.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChoiceOf { .. },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    // Then the charge counter: remove it.
    assert!(s.pending.is_some());
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    let o = s.object(giant).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 3);
    assert_eq!(o.counter(&charge), 0);
}

/// Rules 608.2c / 122.6: "target player puts a +1/+1 counter on each
/// creature they control": that player puts them ("whenever you put one or
/// more counters" is theirs), not the spell's controller.
#[test]
fn counters_a_named_player_puts_are_theirs() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-tally"), "Test Tally", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(EventFilter::new(EventKind::CountersPut).by(Who::You)),
            vec![],
            Effect::gain_life(1),
        ));
    let gift = CardDefinition::sorcery(OracleId::new("test-gift"), "Test Gift", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::performed_by(
            PlayerRef::Target(0),
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, gift)
        .permanent(P1, watcher.clone())
        .permanent(P0, watcher)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Gift").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.stack.len(), 1, "only P1's watcher triggers");
    assert_eq!(s.stack[0].controller, P1);
}

/// Rules 614.1a / 107.1a: "if an opponent would put one or more counters on
/// a permanent or player, they put half that many of each of those kinds
/// of counters instead, rounded down": three become one, one becomes none,
/// and the static's controller's own counters are unchanged.
#[test]
fn an_opponents_counters_are_halved_rounded_down() {
    let halver = CardDefinition::enchantment(OracleId::new("test-halver"), "Halver", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(ObjectFilter::permanent(), None, Who::Opponent)
                .or_players(Who::Any),
            instead: Instead::Half { round_up: false },
        }));
    let grow = |n: i32| {
        let name = format!("test-grow-{n}");
        CardDefinition::instant(OracleId::new(name.clone()), &name, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(n),
            },
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, halver)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P1, grow(3))
        .card_in_hand(P1, grow(1))
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &OracleId::new("test-grow-3"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &OracleId::new("test-grow-1"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rules 614.1a / 122.6: "if [a creature] would die, exile that card with
/// an ice counter on it instead".
#[test]
fn exiled_with_counters_instead_of_dying() {
    let icer = CardDefinition::enchantment(OracleId::new("test-icer"), "Icer", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().opponent_controls(),
            },
            instead: Instead::ExileWithCounters(vec![(CounterKind::Named("ice".into()), 1)]),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, icer)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Grizzly Bears");
    assert_eq!(
        s.object(exiled)
            .unwrap()
            .counter(&CounterKind::Named("ice".into())),
        1
    );
}

/// Rules 122.1 / 122.1f: "remove up to N counters from target creature or
/// opponent": a targeted player's counters are poison counters, and the
/// controller chooses how many.
#[test]
fn remove_up_to_counters_from_a_player() {
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Test Purge", "{0}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::creature()),
            TargetFilter::Player(ControllerFilter::Opponent),
        ]))],
        Effect::remove_up_to_counters(Objects::Target(0), 2),
    );
    let mut s = Scenario::new().card_in_hand(P0, purge).build();
    s.player_mut(P1).set_poison(3);
    let card = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("how many to remove: {:?}", s.pending);
    };
    assert_eq!(options.len(), 3, "none, one or two");
    let s = option(&s, P0, 2);
    assert_eq!(s.player(P1).poison(), 1);
}

/// Rule 603.2c: "whenever one or more loyalty counters are put on
/// planeswalkers you control, put that many +1/+1 counters": counters put
/// on two planeswalkers at once trigger it once, and "that many" is the
/// counters (four), not the planeswalkers (two).
#[test]
fn one_or_more_counters_put_counts_the_counters() {
    let walkers = || {
        ObjectFilter::permanent()
            .with_type(CardType::Planeswalker)
            .you_control()
    };
    let hydra = CardDefinition::creature(
        OracleId::new("test-hydra"),
        "Test Hydra",
        "{0}",
        &["Hydra"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::CountersPut)
                    .object(walkers())
                    .with(EventPredicate::Counter(CounterKind::Loyalty))
                    .by(Who::Any),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("that many"),
    );
    let surge = CardDefinition::sorcery(OracleId::new("test-surge"), "Test Surge", "{0}").spell(
        vec![],
        Effect::PutCounters {
            on: Objects::Matching(walkers()),
            counter: CounterKind::Loyalty,
            count: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .permanent(P0, hydra)
        .permanent(P0, test_jace())
        .permanent(
            P0,
            CardDefinition::planeswalker(
                OracleId::new("test-nissa"),
                "Test Nissa",
                "{0}",
                "Nissa",
                3,
            ),
        )
        .card_in_hand(P0, surge)
        .build();
    let card = s.find_in_hand_named(P0, "Test Surge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    let hydra = s.find_on_battlefield_named(P0, "Test Hydra").unwrap();
    assert_eq!(
        s.object(hydra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
}

fn counter_chooser(options: &[&str], count: u32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-chooser"),
        "Test Chooser",
        "{0}",
        &["Beast"],
        1,
        1,
    )
    .with_ability(Ability::enters_with_counter_choice(
        options
            .iter()
            .map(|o| CounterKind::Named(o.to_string()))
            .collect(),
        count,
    ))
}

fn enter_counter_decision(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Counter,
            ..
        })
    )
}

/// Rules 614.1c / 614.12 / 122.1b: "This creature enters with your choice of
/// a flying counter or a first strike counter on it": asked as it enters,
/// the keyword from the counter.
#[test]
fn a_creature_enters_with_the_counter_kind_chosen() {
    let s = Scenario::new()
        .card_in_hand(P0, counter_chooser(&["flying", "first strike"], 1))
        .build();
    let card = s.find_in_hand_named(P0, "Test Chooser").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(enter_counter_decision(&s), "{:?}", s.pending);
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.len(), 2, "{labels:?}");
    assert!(labels[1].contains("first strike"), "{labels:?}");
    let s = option(&s, P0, 1);
    let id = s.find_on_battlefield_named(P0, "Test Chooser").unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// "Your choice of two different counters on it from among menace,
/// deathtouch, and lifelink": asked twice, the second time without the
/// first kind.
#[test]
fn two_different_counter_kinds_are_chosen_one_after_the_other() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            counter_chooser(&["menace", "deathtouch", "lifelink"], 2),
        )
        .build();
    let card = s.find_in_hand_named(P0, "Test Chooser").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1); // deathtouch
    assert!(enter_counter_decision(&s));
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.len(), 2, "{labels:?}");
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 1); // lifelink (menace, lifelink left)
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield_named(P0, "Test Chooser").unwrap();
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert!(!s.has_keyword(id, Keyword::Menace));
}

/// Rule 122.5: "move all counters from A onto B": every kind; not onto
/// the same object.
#[test]
fn moving_all_counters_moves_every_kind() {
    let mover = CardDefinition::sorcery(OracleId::new("test-mover"), "Test Mover", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::MoveAllCounters {
            from: Objects::Target(0),
            to: Objects::Target(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("flying".into()), 1)
        .card_in_hand(P0, mover)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Mover").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().counters.is_empty());
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// A creature that "can't have counters put on it" (rule 113.6i), and
/// two of its activated abilities: one costs "put a +1/+1 counter on this
/// creature", the other "blight 1".
fn counterless_with_counter_costs() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-counterless"),
        "Counterless",
        "{0}",
        &[],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::cant_have_counters(
        ObjectFilter::creature().you_control(),
        None,
    )))
    .with_ability(Ability::activated(
        vec![Cost::PutCounter {
            counter: CounterKind::PlusOnePlusOne,
            count: 1,
        }],
        vec![],
        Effect::gain_life(1),
    ))
    .with_ability(Ability::activated(
        vec![Cost::Blight(1)],
        vec![],
        Effect::gain_life(1),
    ))
}

/// Rule 118.3 (Blightbeetle's ruling: a cost that puts +1/+1 counters on a
/// creature that can't have them can't be paid): the ability can't be
/// activated, rather than being activated with its cost unpaid.
#[test]
fn a_counter_cost_on_a_creature_that_cant_have_counters_cant_be_paid() {
    let s = Scenario::new()
        .permanent(P0, counterless_with_counter_costs())
        .build();
    let id = s.find_on_battlefield_named(P0, "Counterless").unwrap();
    let err = activate(&s, P0, id, 1, vec![], Payment::default()).unwrap_err();
    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "{err:?}"
    );
}

/// Rules 701.68a-b / 118.3: "blight 1" can't name a creature that can't
/// have -1/-1 counters put on it.
#[test]
fn blighting_a_creature_that_cant_have_counters_cant_pay() {
    let s = Scenario::new()
        .permanent(P0, counterless_with_counter_costs())
        .build();
    let id = s.find_on_battlefield_named(P0, "Counterless").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(id)],
        ..Payment::default()
    };
    let err = activate(&s, P0, id, 2, vec![], payment).unwrap_err();
    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "{err:?}"
    );
}

/// "When you remove the last [kind] counter from this" (Divine
/// Intervention): rules 122.1 / 603.2 — the event records who removed the
/// counters (the controller of the effect that removed them), so the
/// ability triggers only when its controller removed the last one; an
/// opponent's spell removing it doesn't (Divine Intervention's ruling).
#[test]
fn when_you_remove_the_last_counter_checks_who_removed_it() {
    let kind = || CounterKind::Named("doom".into());
    let watcher = |name: &str| {
        CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::you_remove_last_counter(ObjectFilter::attached_self(), kind()),
                    vec![],
                    Effect::gain_life(5),
                )
                .with_text("When you remove the last doom counter, you gain 5 life."),
            )
    };
    let remover = |name: &str| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: kind(),
                count: Amount::Fixed(1),
            },
        )
    };
    let mine = watcher("Mine");
    let theirs = watcher("Theirs");
    let s = Scenario::new()
        .permanent(P0, mine.clone())
        .permanent(P1, theirs.clone())
        .counters(P0, &mine.oracle_id.clone().unwrap(), kind(), 1)
        .counters(P1, &theirs.oracle_id.clone().unwrap(), kind(), 1)
        .card_in_hand(P0, remover("Remover A"))
        .card_in_hand(P0, remover("Remover B"))
        .build();
    let mine = s.find_on_battlefield_named(P0, "Mine").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    let a = s.find_in_hand_named(P0, "Remover A").unwrap();
    let b = s.find_in_hand_named(P0, "Remover B").unwrap();

    // P0 removes the last counter from P1's: P1 didn't remove it.
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            a,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty(), "an opponent removed it: no trigger");
    assert_eq!(s.object(theirs).unwrap().counter(&kind()), 0);

    // P0 removes the last counter from its own: it triggers.
    let s = resolve_top(
        &cast_from(&s, P0, b, vec![Target::Object(mine)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "you removed it: it triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 122.1 / 608.2d: "remove any number of +1/+1 counters from among
/// creatures you control", then "that many": asked for each creature with
/// such counters (none for one without, nor for an opponent's), only of
/// that kind; `LastCount` is the total removed.
#[test]
fn rule_122_1_remove_any_number_of_a_kind_from_among_objects() {
    let bear = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{0}",
            &["Bear"],
            2,
            2,
        )
    };
    let drain = CardDefinition::sorcery(OracleId::new("test-drain"), "Test Drain", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::remove_counters_from_among(
                Objects::Matching(ObjectFilter::creature().you_control()),
                CounterKind::PlusOnePlusOne,
            )
            .named("counters"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("counters"),
            },
        ]),
    );
    let shield = CounterKind::Named("shield".into());
    let s = Scenario::new()
        .permanent(P0, bear("Bear A"))
        .permanent(P0, bear("Bear B"))
        .permanent(P0, bear("Bear C"))
        .permanent(P1, bear("Bear D"))
        .counters(
            P0,
            &OracleId::new("test-Bear A"),
            CounterKind::PlusOnePlusOne,
            2,
        )
        .counters(P0, &OracleId::new("test-Bear A"), shield.clone(), 1)
        .counters(
            P0,
            &OracleId::new("test-Bear B"),
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(
            P1,
            &OracleId::new("test-Bear D"),
            CounterKind::PlusOnePlusOne,
            3,
        )
        .card_in_hand(P0, drain)
        .build();
    let a = s.find_on_battlefield_named(P0, "Bear A").unwrap();
    let b = s.find_on_battlefield_named(P0, "Bear B").unwrap();
    let card = s.find_in_hand_named(P0, "Test Drain").unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let asked = |s: &GameState| {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::RemoveCounters { from, options, .. },
            ..
        }) = &s.pending
        else {
            panic!("how many to remove: {:?}", s.pending);
        };
        (*from, options.len())
    };
    assert_eq!(asked(&s), (Target::Object(a), 3), "none, one or two");
    let s = option(&s, P0, 2);
    assert_eq!(asked(&s), (Target::Object(b), 2), "none or one");
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, life + 3);
    assert_eq!(
        s.object(a).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(s.object(a).unwrap().counter(&shield), 1);
    assert_eq!(
        s.object(b).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Rules 122.5 / 608.2d: "move a counter from target creature onto a second
/// target creature" (Leech Bonder): a counter of any kind, the kind chosen
/// as the ability resolves when the first has more than one; with one kind
/// there's nothing to choose.
#[test]
fn rule_122_5_moving_a_counter_of_a_chosen_kind() {
    let oil = CounterKind::Named("oil".into());
    let s = Scenario::new()
        .battlefield_tapped(P0, &[LEECH_BONDER])
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &BEAR_CUB, oil.clone(), 1)
        .counters(P1, &SIEGE_WURM, oil.clone(), 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bonder = s.find_on_battlefield(P0, &LEECH_BONDER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let to = |from, onto| vec![Target::Object(from), Target::Object(onto)];
    // Not the same creature twice.
    assert!(activate(&s, P0, bonder, 1, to(bear, bear), Payment::from_pool()).is_err());
    let s1 =
        resolve_top(&activate(&s, P0, bonder, 1, to(bear, bonder), Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::CounterKind {
                object,
                options,
                onto,
                ..
            },
        ..
    }) = s1.pending.clone()
    else {
        panic!("a counter kind to choose: {:?}", s1.pending);
    };
    assert_eq!((object, onto), (bear, Some(bonder)));
    let plus = options
        .iter()
        .position(|k| *k == CounterKind::PlusOnePlusOne)
        .unwrap();
    let s1 = option(&s1, P0, plus);
    let counter = |s: &GameState, id, k: &CounterKind| s.object(id).unwrap().counter(k);
    assert_eq!(counter(&s1, bear, &CounterKind::PlusOnePlusOne), 1);
    assert_eq!(counter(&s1, bear, &oil), 1);
    assert_eq!(counter(&s1, bonder, &CounterKind::PlusOnePlusOne), 1);
    // One kind on the Wurm: one oil counter moves, no choice.
    let s2 =
        resolve_top(&activate(&s, P0, bonder, 1, to(wurm, bear), Payment::from_pool()).unwrap());
    assert!(s2.pending.is_none());
    assert_eq!(counter(&s2, wurm, &oil), 2);
    assert_eq!(counter(&s2, bear, &oil), 2);
}

/// Rules 122.1f / 101.2: "You can't get poison counters": no poison
/// counter is put on that player, while other counters (energy) still are.
#[test]
fn rule_122_1f_a_player_who_cant_get_poison_counters() {
    let ward = CardDefinition::enchantment(OracleId::new("test-antidote"), "Test Antidote", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_get_counters(
            Who::You,
            Some(CounterKind::poison()),
        )));
    let s = Scenario::new().permanent(P1, ward).build();
    let s = cast_poison_spell(&s, Effect::poison_counters(PlayerRef::Target(0), 3));
    assert_eq!(s.player(P1).poison(), 0);
    let s = cast_poison_spell(&s, Effect::energy(PlayerRef::Target(0), 2));
    assert_eq!(s.player(P1).energy(), 2, "other kinds of counters still");
}

/// Rules 122.6 / 608.2d: "choose a counter on target permanent or
/// suspended card. Remove that counter from it or put another of those
/// counters on it" (Clockspinning's shape): with two kinds, the kind is
/// chosen first, then whether to remove one or add one.
#[test]
fn rule_122_6_choose_a_counter_then_remove_it_or_add_another() {
    let spin = CardDefinition::instant(OracleId::new("test-spin"), "Spin", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::permanent(), ObjectFilter::suspended()]),
        )],
        Effect::another_counter_of_chosen_kind(0).or_remove_it(),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spin)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mut s = s;
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let obj = s.object_mut(bears).unwrap();
    obj.counters.insert(CounterKind::PlusOnePlusOne, 2);
    obj.counters.insert(CounterKind::time(), 1);
    let card = s.find_in_hand_named(P0, "Spin").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CounterKind { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    let plus = options
        .iter()
        .position(|k| *k == CounterKind::PlusOnePlusOne)
        .unwrap();
    let s = option(&s, P0, plus);
    // Remove one (option 0) or put another (option 1).
    let removed = option(&s, P0, 0);
    assert_eq!(
        removed
            .object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let added = option(&s, P0, 1);
    assert_eq!(
        added
            .object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(
        added.object(bears).unwrap().counter(&CounterKind::time()),
        1
    );
}

/// Rules 122.1 / 107.3a: "{X}: Remove up to X counters from target
/// permanent" (Hex Parasite): up to the X announced, the number removed
/// being "for each counter removed this way".
#[test]
fn rule_122_1_remove_up_to_x_counters() {
    let parasite = CardDefinition::creature(
        OracleId::new("test-parasite"),
        "Test Parasite",
        "{1}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::seq(vec![
                Effect::RemoveUpToCounters {
                    from: Objects::Target(0),
                    max: Amount::X,
                }
                .named("counters"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("counters"),
                },
            ]),
        )
        .with_text("{X}: Remove up to X counters from target permanent."),
    );
    let s = Scenario::new()
        .permanent(P0, parasite)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Parasite").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = activate_x(
        &s,
        P0,
        me,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        2,
    )
    .unwrap();
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("how many to remove: {:?}", s.pending);
    };
    assert_eq!(options.len(), 3, "none, one or two: X is 2");
    let s = option(&s, P0, 2);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 122.1: "a creature with three or more level counters on it": the
/// number of counters of that kind on one object, at least N; two level
/// counters aren't enough, and counters of another kind don't count.
#[test]
fn rule_122_1_a_creature_with_n_or_more_counters_of_a_kind() {
    let level = CounterKind::Named("level".into());
    let drake = CardDefinition::creature(
        OracleId::new("test-drake"),
        "Drake",
        "{0}",
        &["Drake"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counters_at_least(level.clone(), 3),
                ),
                what: Aggregate::Count,
            },
            n: 1,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ));
    for (counters, kind, power) in [
        (3, level.clone(), 4),
        (2, level.clone(), 1),
        (3, CounterKind::PlusOnePlusOne, 1),
    ] {
        let s = Scenario::new()
            .permanent(P0, drake.clone())
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, kind, counters)
            .build();
        let d = s.find_on_battlefield_named(P0, "Drake").unwrap();
        assert_eq!(s.power(d), Some(power), "{counters} counters");
    }
}

/// Rules 122.6a / 608.2h: "return it to the battlefield with the number and
/// kind of counters that were on it".
#[test]
fn a_card_can_return_with_the_counters_the_permanent_had() {
    let coffin = CardDefinition::instant(OracleId::new("test-coffin"), "Coffin", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::call("creature", Objects::Target(0)),
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::EntersWithCountersOf {
                what: Objects::named("exiled"),
                of: Objects::named("creature"),
            },
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::Named("charge".into()), 1)
        .card_in_hand(P0, coffin)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Coffin").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(back, bear);
    let o = s.object(back).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 2);
    assert_eq!(o.counter(&CounterKind::Named("charge".into())), 1);
}

/// "Distribute three -1/-1 counters among one, two, or three target
/// creatures. For each -1/-1 counter you put on a creature this way, remove
/// a -1/-1 counter from that creature at the beginning of the next end
/// step": as many as were put on each (rules 603.7c, 608.2h), the counters
/// already there staying.
#[test]
fn counters_put_this_way_are_removed_later_from_each_creature() {
    let kind = || CounterKind::MinusOneMinusOne;
    let on_it = EventFilter::new(EventKind::CountersPut)
        .object(ObjectFilter::permanent().among(Objects::Affected))
        .with(EventPredicate::Counter(kind()));
    let swarm = CardDefinition::sorcery(OracleId::new("test-swarm"), "Test Swarm", "{0}").spell(
        vec![TargetSpec::creature().divided_among_at_most(3, 3)],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: kind(),
                count: Amount::Listings,
            },
            Effect::ForEachObject {
                what: Objects::EachTarget,
                effect: Box::new(Effect::seq(vec![
                    Effect::call("it", Objects::Affected),
                    Effect::call_amount(
                        "put",
                        Amount::SumEvents {
                            event: on_it,
                            window: Window::ThisResolution,
                        },
                    ),
                    Effect::Delayed {
                        at: mtg_engine::state::DelayedAt::NextEndStep,
                        effect: Box::new(Effect::RemoveCounters {
                            from: Objects::named("it"),
                            counter: kind(),
                            count: Amount::named("put"),
                        }),
                        targets: vec![],
                        this_turn: false,
                    },
                ])),
            },
        ]),
    );
    let big = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{0}",
            &["Wall"],
            0,
            9,
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, swarm)
        .permanent(P0, big("One"))
        .permanent(P0, big("Two"))
        .build();
    let one = s.find_on_battlefield_named(P0, "One").unwrap();
    let two = s.find_on_battlefield_named(P0, "Two").unwrap();
    let mut s = s;
    // One each already there, which stay.
    for id in [one, two] {
        s.object_mut(id).unwrap().counters.insert(kind(), 1);
    }
    let card = s.find_in_hand_named(P0, "Test Swarm").unwrap();
    let to = [one, one, two].map(Target::Object).to_vec();
    let s = resolve_top(&cast_from(&s, P0, card, to, Payment::default()).unwrap());
    let count = |s: &GameState, id| s.object(id).unwrap().counter(&kind());
    assert_eq!((count(&s, one), count(&s, two)), (3, 2));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_stack(&s);
    assert_eq!((count(&s, one), count(&s, two)), (1, 1));
}

/// Rule 122.5: moving a counter removes it from the object it's on and puts
/// it on the other: "whenever one or more counters are removed" and
/// "whenever the last counter is removed" see it, whichever words move it.
#[test]
fn rule_122_5_a_moved_counter_is_removed_from_where_it_was() {
    for (name, effect, left) in [
        (
            "one",
            Effect::MoveCounters {
                from: Objects::Target(0),
                to: Objects::Target(1),
                counter: Some(CounterKind::PlusOnePlusOne),
                count: Some(Amount::Fixed(1)),
            },
            2,
        ),
        (
            "all",
            Effect::MoveAllCounters {
                from: Objects::Target(0),
                to: Objects::Target(1),
            },
            0,
        ),
    ] {
        let mover = CardDefinition::instant(OracleId::new("test-mover"), "Mover", "{0}")
            .spell(vec![TargetSpec::creature(), TargetSpec::creature()], effect);
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
            .card_in_hand(P0, mover)
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let card = s.find_in_hand_named(P0, "Mover").unwrap();
        let targets = vec![Target::Object(cub), Target::Object(bears)];
        let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
        assert!(
            s.history.this_turn.iter().any(|e| matches!(
                e,
                GameEvent::CountersRemoved { object, count, remaining, by: Some(P0), .. }
                    if *object == cub && *count == 3 - left && *remaining == left
            )),
            "{name}: {:?}",
            s.history.this_turn
        );
        assert_eq!(
            s.object(bears)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            3 - left
        );
    }
}

/// "Whenever you put one or more counters on another creature, you put the
/// same number and kind of counters on this creature" (rules 122.6,
/// 603.2c): the kinds put on a creature together are one event, so one
/// trigger with them all; each creature is its own trigger.
#[test]
fn putting_the_same_number_and_kind_of_counters() {
    let named = |n: &str| CounterKind::Named(n.into());
    let avenger = CardDefinition::creature(
        OracleId::new("test-avenger"),
        "Test Avenger",
        "{1}",
        &["Hero"],
        4,
        4,
    )
    .with_ability(Ability::triggered(
        Trigger::OneOrMoreOnEach(
            EventFilter::new(EventKind::CountersPut)
                .by(Who::You)
                .object(ObjectFilter::creature().other()),
        ),
        vec![],
        Effect::PutThoseCounters { on: Objects::This },
    ));
    let put = |on: Objects, counter: CounterKind, n: i32| Effect::PutCounters {
        on,
        counter,
        count: Amount::Fixed(n),
    };
    let cast_it = |s: &GameState, targets: Vec<TargetSpec>, chosen: Vec<Target>, effect| {
        let spell = CardDefinition::sorcery(OracleId::new("test-boon"), "Test Boon", "{0}")
            .spell(targets, effect);
        let s = Scenario::new().card_in_hand(P0, spell).add_to(s);
        let card = s.find_in_hand_named(P0, "Test Boon").unwrap();
        resolve_top(&cast_from(&s, P0, card, chosen, Payment::from_pool()).unwrap())
    };
    let s = Scenario::new()
        .permanent(P0, avenger)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Avenger").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let count = |s: &GameState, kind: &CounterKind| s.object(me).unwrap().counter(kind);

    // "Put two +1/+1 counters and a flying counter on target creature."
    let both = cast_it(
        &s,
        vec![TargetSpec::creature()],
        vec![Target::Object(cub)],
        Effect::seq(vec![
            put(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            put(Objects::Target(0), named("flying"), 1),
        ]),
    );
    assert_eq!(both.stack.len(), 1, "one event, one trigger");
    // What was put is known even if the creature is gone or has changed.
    let both = resolve_top(&both);
    assert_eq!(count(&both, &CounterKind::PlusOnePlusOne), 2);
    assert_eq!(count(&both, &named("flying")), 1);
    assert!(both.stack.is_empty(), "its own counters don't trigger it");

    // On two creatures: a trigger for each.
    let two = cast_it(
        &s,
        vec![],
        vec![],
        put(
            Objects::Matching(
                ObjectFilter::creature()
                    .you_control()
                    .other_than(Objects::Matching(ObjectFilter::creature().subtype("Hero"))),
            ),
            CounterKind::PlusOnePlusOne,
            1,
        ),
    );
    assert_eq!(two.stack.len(), 2);
    let two = resolve_top(&resolve_top(&two));
    assert_eq!(count(&two, &CounterKind::PlusOnePlusOne), 2);
    assert_eq!(two.power(bears), Some(3));

    // Two instructions are two events.
    let then = cast_it(
        &s,
        vec![TargetSpec::creature(), TargetSpec::creature()],
        vec![Target::Object(cub), Target::Object(bears)],
        Effect::seq(vec![
            put(Objects::Target(0), named("flying"), 1),
            put(Objects::Target(1), CounterKind::PlusOnePlusOne, 1),
            put(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
        ]),
    );
    assert_eq!(then.stack.len(), 3);
    let then = resolve_top(&resolve_top(&resolve_top(&then)));
    assert_eq!(count(&then, &CounterKind::PlusOnePlusOne), 4);
    assert_eq!(count(&then, &named("flying")), 1);

    // Put on it alone: nothing to copy.
    let own = cast_it(
        &s,
        vec![TargetSpec::creature()],
        vec![Target::Object(me)],
        put(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
    );
    assert!(own.stack.is_empty());
}

/// Rules 122.6 / 603.2c: "put a flying counter and two +1/+1 counters on
/// this" is one event of counters being put; two instructions putting the
/// same kind are two. "One of each of those kinds" are that event's.
#[test]
fn counters_of_several_kinds_are_put_together() {
    let put = |counter, n| Effect::PutCounters {
        on: Objects::This,
        counter,
        count: Amount::Fixed(n),
    };
    let flying = || CounterKind::Named("flying".to_string());
    let trainee = CardDefinition::creature(
        OracleId::new("test-trainee"),
        "Test Trainee",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::seq(vec![put(flying(), 1), put(CounterKind::PlusOnePlusOne, 2)]),
        )
        .with_text("{0}: Together."),
    )
    .with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::seq(vec![
                put(CounterKind::PlusOnePlusOne, 1),
                put(CounterKind::PlusOnePlusOne, 1),
            ]),
        )
        .with_text("{0}: One after the other."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMoreOnEach(
                EventFilter::new(EventKind::CountersPut)
                    .by(Who::You)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::PutCountersOfThoseKinds {
                on: Objects::Matching(ObjectFilter::creature().other()),
            },
        )
        .with_text("Whenever you put one or more counters on this creature, ..."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, trainee)
        .build();
    let trainee = s.find_on_battlefield_named(P0, "Test Trainee").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let after =
        |i: usize| resolve_top(&activate(&s, P0, trainee, i, vec![], Payment::default()).unwrap());
    let together = after(0);
    assert_eq!(together.stack.len(), 1);
    let together = resolve_top(&together);
    let bear = together.object(bear).unwrap();
    assert_eq!(bear.counter(&flying()), 1);
    assert_eq!(bear.counter(&CounterKind::PlusOnePlusOne), 1);
    assert_eq!(after(1).stack.len(), 2);
}

/// Rule 122.5: moving a counter of each kind the other permanent lacks.
#[test]
fn a_counter_of_each_new_kind_moves() {
    let kind = |k: &str| CounterKind::Named(k.to_string());
    let mover = CardDefinition::instant(OracleId::new("test-mover"), "Test Mover", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::MoveCounterOfEachNewKind {
            from: Objects::Target(0),
            to: Objects::Target(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, kind("charge"), 2)
        .counters(P1, &GRIZZLY_BEARS, kind("charge"), 1)
        .card_in_hand(P0, mover)
        .build();
    let from = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let to = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Mover").unwrap();
    let targets = vec![Target::Object(from), Target::Object(to)];
    let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
    let after = [from, to].map(|id| {
        let o = s.object(id).unwrap();
        (
            o.counter(&CounterKind::PlusOnePlusOne),
            o.counter(&kind("charge")),
        )
    });
    assert_eq!(after, [(1, 2), (1, 1)]);
}

/// Rules 122.1b / 702.11d: a counter can give a variant of hexproof, and what
/// asks which counters an object's abilities amount to tells the variants
/// apart, though "a card with hexproof" is one with either (702.11e).
#[test]
fn rule_122_1b_hexproof_from_a_quality_counters() {
    let hexproof_from =
        |c: Color| Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).color(c));
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .counters(
            P0,
            &SAVANNAH_LIONS,
            CounterKind::Named("hexproof from red".to_string()),
            1,
        )
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let at = |card: &OracleId| {
        try_cast(
            &s,
            P1,
            card,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
    };
    assert!(at(&LIGHTNING_BOLT).is_err(), "red");
    assert!(at(&GIANT_GROWTH).is_ok(), "green");
    let has = |f: ObjectFilter| s.objects_matching(&f, P0, None).contains(&lions);
    assert!(has(
        ObjectFilter::creature().with_what_counter_gives("hexproof from red")
    ));
    assert!(!has(
        ObjectFilter::creature().with_what_counter_gives("hexproof from blue")
    ));
    assert!(!has(
        ObjectFilter::creature().with_what_counter_gives("hexproof")
    ));
    assert!(has(ObjectFilter::creature().with_keyword(Keyword::Hexproof)));
    // Rule 702.11f: several qualities are several abilities.
    let two = CardDefinition::creature(OracleId::new("test-two"), "Test Two", "{0}", &[], 1, 1)
        .with_ability(hexproof_from(Color::White))
        .with_ability(hexproof_from(Color::Black));
    let s = Scenario::new().permanent(P0, two).build();
    let two = s.find_on_battlefield_named(P0, "Test Two").unwrap();
    for (quality, held) in [("white", true), ("black", true), ("green", false)] {
        let f =
            ObjectFilter::creature().with_what_counter_gives(&format!("hexproof from {quality}"));
        let found = s.objects_matching(&f, P0, None).contains(&two);
        assert_eq!(found, held, "{quality}");
    }
}

/// Rules 122.5 / 608.2d: "move any number of counters from among creatures
/// you control onto that creature": its controller chooses how many of each
/// kind leave each creature, then they move at once; those on the creature
/// itself stay, and none of an opponent's creatures loses any.
#[test]
fn rule_122_5_moving_any_number_of_counters() {
    let mover = CardDefinition::instant(OracleId::new("test-mover"), "Test Mover", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::MoveAnyCounters {
            from: Objects::Matching(ObjectFilter::creature().you_control()),
            to: Objects::Target(0),
        },
    );
    let flying = || CounterKind::Named("flying".to_string());
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &SAVANNAH_LIONS, flying(), 1)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P0, mover)
        .build();
    let id = |s: &GameState, p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (lions, cub, bears) = (
        id(&s, P0, &SAVANNAH_LIONS),
        id(&s, P0, &BEAR_CUB),
        id(&s, P0, &GRIZZLY_BEARS),
    );
    let mover = s.find_in_hand_named(P0, "Test Mover").unwrap();
    let mut s = resolve_top(
        &cast_from(
            &s,
            P0,
            mover,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let mut asked = 0;
    while let Some(Decision::EffectChoice {
        choice:
            EffectChoice::RemoveCounters {
                from,
                options,
                onto,
            },
        ..
    }) = s.pending.clone()
    {
        asked += 1;
        assert_eq!(onto, Some(bears));
        // All of the Lions' +1/+1 counters and the flying one, none of the
        // Cub's.
        let n = if from == Target::Object(lions) {
            options.len() - 1
        } else {
            0
        };
        s = option(&s, P0, n);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(asked, 3);
    let count = |id: ObjectId, k: &CounterKind| s.object(id).unwrap().counter(k);
    assert_eq!(count(lions, &CounterKind::PlusOnePlusOne), 0);
    assert_eq!(count(lions, &flying()), 0);
    assert_eq!(count(cub, &CounterKind::PlusOnePlusOne), 1);
    assert_eq!(count(bears, &CounterKind::PlusOnePlusOne), 3);
    assert_eq!(count(bears, &flying()), 1);
    let giant = id(&s, P1, &HILL_GIANT);
    assert_eq!(count(giant, &CounterKind::PlusOnePlusOne), 1);
}

/// Rules 122.1 / 608.2d: "remove up to three stun counters from among
/// permanents": object by object, never more than what's left of the three.
#[test]
fn remove_up_to_a_number_of_a_kind_from_among_objects() {
    let thaw = CardDefinition::sorcery(OracleId::new("test-thaw"), "Test Thaw", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::remove_up_to_counters_from_among(
                Objects::Matching(ObjectFilter::permanent()),
                CounterKind::Named("stun".into()),
                3,
            )
            .named("counters"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("counters"),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .counters(P0, &BEAR_CUB, CounterKind::Named("stun".into()), 2)
        .counters(P1, &SERRA_ANGEL, CounterKind::Named("stun".into()), 5)
        .counters(P1, &LLANOWAR_ELVES, CounterKind::Named("stun".into()), 1)
        .card_in_hand(P0, thaw)
        .build();
    let card = s.find_in_hand_named(P0, "Test Thaw").unwrap();
    let begun = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    // How many it may remove from the next one asked about.
    let most = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::RemoveCounters { options, .. },
            ..
        }) => Some(options.len() - 1),
        None => None,
        other => panic!("{other:?}"),
    };
    let answer = |s: &GameState, option| {
        apply(
            s,
            GameAction::ChooseOption { player: P0, option },
            &ApplyFlags::NONE,
        )
        .unwrap()
    };
    let left = |s: &GameState| -> u32 {
        s.permanents()
            .map(|o| o.counter(&CounterKind::Named("stun".into())))
            .sum()
    };
    assert_eq!(most(&begun), Some(2));
    let s = answer(&begun, 2);
    assert_eq!(most(&s), Some(1), "one of the three left");
    let s = answer(&s, 1);
    assert_eq!(most(&s), None, "all three removed");
    assert_eq!((left(&s), s.player(P0).life), (5, 23));
    // None is a choice.
    let mut s = answer(&begun, 0);
    assert_eq!(most(&s), Some(3));
    while s.pending.is_some() {
        s = answer(&s, 0);
    }
    assert_eq!((left(&s), s.player(P0).life), (8, 20));
}

/// Rules 122.1 / 601.2f: "this spell costs {1} less to cast for each counter
/// among players and permanents": every kind, every player's, and those on
/// any permanent, none on a card elsewhere.
#[test]
fn counters_among_players_and_permanents() {
    let sloth = CardDefinition::creature(
        OracleId::new("test-sloth"),
        "Sloth",
        "{9}",
        &["Sloth"],
        8,
        8,
    )
    .with_ability(Ability::CostsLessBy(Amount::Minus(
        Box::new(Amount::PlayerCountersOfAllKinds(PlayerRef::EachPlayer)),
        Box::new(Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent()),
                what: Aggregate::TotalCountersOfAllKinds,
            }),
            -1,
        )),
    )));
    let mut s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .card_in_hand(P0, sloth)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    s.player_mut(P0).set_counter(CounterKind::rad(), 2);
    s.player_mut(P0).set_counter(CounterKind::energy(), 1);
    s.player_mut(P1).set_counter(CounterKind::poison(), 2);
    let card = s.find_in_hand_named(P0, "Sloth").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
    s.player_mut(P1).set_counter(CounterKind::poison(), 1);
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

/// Rules 122.1 / 608.2d: "remove three quest counters from among permanents
/// you control": exactly three in all, several from one permanent if its
/// controller likes; only what's a choice is asked; with fewer, all of them
/// (609.3).
#[test]
fn an_exact_number_of_counters_from_among_permanents() {
    let quest = || CounterKind::Named("quest".into());
    let start = |on_bears, on_giant| {
        let remove = CardDefinition::instant(OracleId::new("test-remove"), "Remove", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::remove_n_counters_from_among(
                    3,
                    quest(),
                    Objects::Matching(ObjectFilter::permanent().you_control()),
                )
                .named("removed"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("removed"),
                },
            ]),
        );
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, quest(), on_bears)
            .counters(P0, &HILL_GIANT, quest(), on_giant)
            .card_in_hand(P0, remove)
            .build();
        let card = s.find_in_hand_named(P0, "Remove").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let left = |s: &GameState| {
        [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| s.object(bf(s, P0, c)).unwrap().counter(&quest()))
    };
    // From the Bears one, two or three: the Giant has two.
    let s = start(4, 2);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(options.len(), 3);
    for (picked, after) in [(0, [3, 0]), (1, [2, 1]), (2, [1, 2])] {
        let s = option(&s, P0, picked);
        assert!(s.pending.is_none(), "the rest comes from the Giant");
        assert_eq!(left(&s), after);
        assert_eq!(s.player(P0).life, 23);
    }
    for (on_bears, on_giant, life) in [(2, 1, 23), (0, 3, 23), (1, 1, 22), (0, 0, 20)] {
        let s = start(on_bears, on_giant);
        assert!(s.pending.is_none(), "nothing to choose");
        assert_eq!(left(&s), [0, 0]);
        assert_eq!(s.player(P0).life, life);
    }
}

/// An enchantment that gains its controller 1 life whenever one or more
/// `counter` counters are removed from a permanent.
fn removal_watcher(counter: CounterKind) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::counters_removed(ObjectFilter::permanent(), counter, false),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

/// A free sorcery with this effect on target permanents, cast at `targets`
/// and resolved.
fn run_on(s: &GameState, effect: Effect, targets: &[ObjectId]) -> GameState {
    let specs = targets
        .iter()
        .map(|_| TargetSpec::object(ObjectFilter::permanent()))
        .collect();
    let card =
        CardDefinition::sorcery(OracleId::new("test-run"), "Test Run", "{0}").spell(specs, effect);
    let s = Scenario::new().card_in_hand(P0, card).add_to(s);
    let card = s.find_in_hand_named(P0, "Test Run").unwrap();
    let targets = targets.iter().map(|id| Target::Object(*id)).collect();
    resolve_top(&cast_from(&s, P0, card, targets, Payment::from_pool()).unwrap())
}

fn counters_on(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

/// Rules 122.1d / 603.2: the stun counter removed instead of untapping is a
/// counter removed.
#[test]
fn rule_122_1d_a_stun_counter_removed_instead_of_untapping_triggers() {
    let s = Scenario::new()
        .permanent(P0, removal_watcher(named("stun")))
        .battlefield_tapped(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, named("stun"), 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = run_on(&s, Effect::Untap(Objects::Target(0)), &[bear]);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(counters_on(&s, bear, &named("stun")), 0);
    assert_eq!(s.stack.len(), 1, "one counter was removed");
}

/// Rule 122.5: a counter that moves is removed from the object it's on.
#[test]
fn rule_122_5_moving_a_counter_removes_it() {
    let plus = CounterKind::PlusOnePlusOne;
    let s = Scenario::new()
        .permanent(P0, removal_watcher(plus.clone()))
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, plus.clone(), 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (from, to) = (Objects::Target(0), Objects::Target(1));
    let one = Effect::MoveCounters {
        from: from.clone(),
        to: to.clone(),
        counter: Some(plus.clone()),
        count: Some(Amount::Fixed(1)),
    };
    for (effect, left) in [(one, 1), (Effect::MoveAllCounters { from, to }, 0)] {
        let s = run_on(&s, effect, &[bears, cub]);
        assert_eq!(counters_on(&s, bears, &plus), left);
        assert_eq!(counters_on(&s, cub, &plus), 2 - left);
        assert_eq!(s.stack.len(), 1, "one event removed them");
    }
}

/// "[Kind] counters can't be removed from permanents your opponents
/// control."
fn keeper(counter: Option<CounterKind>) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-keeper"), "Test Keeper", "{0}").with_ability(
        Ability::Static(StaticAbility::cant_lose_counters(
            ObjectFilter::permanent().opponent_controls(),
            counter,
        )),
    )
}

/// Rules 122.1d / 101.2: when a stun counter can't be removed, its permanent
/// doesn't untap and keeps the counter, in the untap step or by an effect.
/// Permanents the effect isn't about untap as ever.
#[test]
fn a_stun_counter_that_cant_be_removed_keeps_its_permanent_tapped() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .active_player(P1)
        .permanent(P1, keeper(Some(named("stun"))))
        .battlefield_tapped(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, named("stun"), 1)
        .unknown_library(P0, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let other = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(other).unwrap().tapped);
    let s = run_on(&s, Effect::Untap(Objects::Target(0)), &[bear]);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(counters_on(&s, bear, &named("stun")), 1);
}

/// Rules 118.3 / 118.11: a cost can't be paid by untapping a permanent whose
/// stun counter can't be removed instead; when it can, that pays the cost.
#[test]
fn untap_costs_with_a_stun_counter() {
    let untapper = || {
        CardDefinition::artifact(OracleId::new("test-untapper"), "Test Untapper", "{0}")
            .with_ability(Ability::activated(
                vec![Cost::Untap],
                vec![],
                Effect::gain_life(1),
            ))
            .with_ability(Ability::activated(
                vec![Cost::UntapMatching {
                    filter: ObjectFilter::permanent().you_control(),
                    count: 1,
                }],
                vec![],
                Effect::gain_life(1),
            ))
    };
    let board = |kept: bool| {
        let s = Scenario::new().permanent_tapped(P0, untapper()).counters(
            P0,
            &OracleId::new("test-untapper"),
            named("stun"),
            1,
        );
        let s = if kept {
            s.permanent(P1, keeper(Some(named("stun"))))
        } else {
            s
        }
        .build();
        let id = s.find_on_battlefield_named(P0, "Test Untapper").unwrap();
        (s, id)
    };
    let untapping = |id| Payment {
        additional: vec![AdditionalCost::Untap(vec![id])],
        ..Payment::default()
    };
    let (s, id) = board(true);
    for (index, payment) in [(0, Payment::default()), (1, untapping(id))] {
        let err = activate(&s, P0, id, index, vec![], payment).unwrap_err();
        assert!(
            matches!(err, InvalidAction::CannotPayCost { .. }),
            "{err:?}"
        );
    }
    let offered = queries::abilities(&s, id, None);
    assert!(offered[1].costs[0].candidates.is_empty());
    let (s, id) = board(false);
    for (index, payment) in [(0, Payment::default()), (1, untapping(id))] {
        let s = activate(&s, P0, id, index, vec![], payment).unwrap();
        assert!(s.object(id).unwrap().tapped);
        assert_eq!(counters_on(&s, id, &named("stun")), 0);
    }
}

/// Rules 122.5 / 608.2d / 101.2: counters that can't be removed don't move,
/// and aren't among those an effect lets a player remove.
#[test]
fn counters_that_cant_be_removed_dont_move_and_arent_offered() {
    let plus = CounterKind::PlusOnePlusOne;
    let s = Scenario::new()
        .permanent(P1, keeper(Some(named("stun"))))
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, named("stun"), 2)
        .counters(P0, &GRIZZLY_BEARS, plus.clone(), 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (from, to) = (Objects::Target(0), Objects::Target(1));
    let left = |s: &GameState| {
        let on = |id, kind: &CounterKind| counters_on(s, id, kind);
        assert!(s.pending.is_none(), "{:?}", s.pending);
        assert_eq!(on(bears, &named("stun")), 2);
        assert_eq!(on(cub, &named("stun")), 0);
        (on(bears, &plus), on(cub, &plus))
    };
    let all = Effect::MoveAllCounters {
        from: from.clone(),
        to: to.clone(),
    };
    assert_eq!(left(&run_on(&s, all, &[bears, cub])), (0, 1));
    let moving = |counter| Effect::MoveCounters {
        from: from.clone(),
        to: to.clone(),
        counter,
        count: Some(Amount::Fixed(1)),
    };
    let stun = moving(Some(named("stun")));
    assert_eq!(left(&run_on(&s, stun, &[bears, cub])), (1, 0));
    // One kind can move: nothing to choose.
    let any = moving(None);
    assert_eq!(left(&run_on(&s, any, &[bears, cub])), (0, 1));
    let chosen = Effect::MoveChosenCounters {
        from: from.clone(),
        to: to.clone(),
    };
    assert_eq!(left(&run_on(&s, chosen, &[bears, cub])), (0, 1));
    let each_kind = Effect::MoveCounterOfEachNewKind {
        from: from.clone(),
        to: to.clone(),
    };
    assert_eq!(left(&run_on(&s, each_kind, &[bears, cub])), (0, 1));
    let any_number = Effect::MoveAnyCounters {
        from: from.clone(),
        to: to.clone(),
    };
    // Only the +1/+1 counter is asked about: none or one.
    let asked = run_on(&s, any_number, &[bears, cub]);
    assert_eq!(left(&option(&asked, P0, 1)), (0, 1));
    let every = Effect::RemoveAllCounters(from.clone());
    assert_eq!(left(&run_on(&s, every, &[bears])), (0, 0));
    let three = Effect::RemoveCountersOfAnyKind {
        from: from.clone(),
        count: Amount::Fixed(3),
    };
    assert_eq!(left(&run_on(&s, three, &[bears])), (0, 0));
    // "Remove that counter or put another": only one can be chosen.
    let either = Effect::ChoiceOf(vec![
        Effect::RemoveCounters {
            from: from.clone(),
            counter: named("stun"),
            count: Amount::Fixed(1),
        },
        Effect::PutCounters {
            on: from,
            counter: plus.clone(),
            count: Amount::Fixed(1),
        },
    ]);
    assert_eq!(left(&run_on(&s, either, &[bears])), (2, 0));
}

/// Rules 118.3 / 101.2: counters that can't be removed can't pay for a cost,
/// and aren't offered for one.
#[test]
fn counters_that_cant_be_removed_pay_no_cost() {
    let id = OracleId::new("test-remover");
    let card = remover(1, Effect::gain_life(1))
        .with_ability(Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("oil"),
                count: 1,
            }],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(
            vec![Cost::RemoveXCounters(named("oil"))],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Loyalty(-1)],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P1, keeper(None))
        .permanent(P0, card)
        .counters(P0, &id, named("oil"), 2)
        .counters(P0, &id, CounterKind::Loyalty, 2)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Remover").unwrap();
    let choices = &queries::abilities(&s, me, None)[0].costs;
    assert!(choices[0].counters.is_empty());
    for (index, payment, x) in [
        (0, removing(vec![(me, named("oil"), 1)]), 0),
        (1, Payment::default(), 0),
        (2, Payment::default(), 1),
        (3, Payment::default(), 0),
    ] {
        let err = activate_x(&s, P0, me, index, vec![], payment, x).unwrap_err();
        assert!(
            matches!(err, InvalidAction::CannotPayCost { .. }),
            "{index}: {err:?}"
        );
    }
    // Rule 107.3a: X can be 0.
    assert!(activate_x(&s, P0, me, 2, vec![], Payment::default(), 0).is_ok());
}

/// Rules 704.5q / 704.5r / 101.2: state-based actions remove no counters
/// that can't be removed, and the game goes on.
#[test]
fn state_based_actions_with_counters_that_cant_be_removed() {
    let (plus, minus) = (CounterKind::PlusOnePlusOne, CounterKind::MinusOneMinusOne);
    let at_most_one = CardDefinition::artifact(OracleId::new("test-full"), "Test Full", "{0}")
        .with_ability(Ability::Static(StaticAbility::MaxCounters {
            counter: named("dream"),
            max: 1,
        }));
    let after = |kept: Option<CounterKind>| {
        let s = Scenario::new()
            .permanent(P1, keeper(kept))
            .permanent(P0, at_most_one.clone())
            .counters(P0, &OracleId::new("test-full"), named("dream"), 3)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, plus.clone(), 2)
            .counters(P0, &GRIZZLY_BEARS, minus.clone(), 1)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let full = s.find_on_battlefield_named(P0, "Test Full").unwrap();
        let s = act(&s, GameAction::pass(P0));
        (
            counters_on(&s, bears, &plus),
            counters_on(&s, bears, &minus),
            counters_on(&s, full, &named("dream")),
        )
    };
    assert_eq!(after(None), (2, 1, 3));
    assert_eq!(after(Some(plus.clone())), (2, 0, 1), "the others still go");
    assert_eq!(after(Some(named("stun"))), (1, 0, 1));
}

/// Rules 122.1 / 608.2d: "remove any number of counters from among
/// permanents": of any kinds, each kind on each permanent asked about by
/// itself, whoever controls it; the total is the number removed this way.
/// Counters that can't be removed aren't asked about.
#[test]
fn rule_122_1_remove_any_number_of_any_kinds_from_among_permanents() {
    let plus = CounterKind::PlusOnePlusOne;
    let s = Scenario::new()
        .permanent(P1, keeper(Some(named("stun"))))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, plus.clone(), 2)
        .counters(P0, &GRIZZLY_BEARS, named("oil"), 1)
        .counters(P0, &GRIZZLY_BEARS, named("stun"), 1)
        .counters(P1, &BEAR_CUB, named("oil"), 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let everywhere = Objects::Matching(ObjectFilter::permanent());
    let effect = Effect::seq(vec![
        Effect::remove_counters_from_among(everywhere, None).named("removed"),
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::named("removed"),
        },
    ]);
    // Answers each question with the most (`all`) or none, and lists them.
    let played = |all: bool| {
        let mut s = run_on(&s, effect.clone(), &[]);
        let mut asked = vec![];
        while let Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::RemoveCounters { from, options, .. },
        }) = s.pending.clone()
        {
            let last = options.len() - 1;
            let Target::Object(from) = from else {
                panic!("{from:?}");
            };
            asked.push((from, options[last].clone()));
            s = option(&s, P0, if all { last } else { 0 });
        }
        assert!(s.pending.is_none());
        (s, asked)
    };
    let (s, asked) = played(true);
    assert_eq!(asked.len(), 3, "{asked:?}");
    for one in [
        (mine, vec![(plus.clone(), 2)]),
        (mine, vec![(named("oil"), 1)]),
        (theirs, vec![(named("oil"), 3)]),
    ] {
        assert!(asked.contains(&one), "{asked:?}");
    }
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(
        s.object(mine).unwrap().counters.len(),
        1,
        "the stun counter"
    );
    assert!(s.object(theirs).unwrap().counters.is_empty());
    let (s, asked) = played(false);
    assert_eq!(
        asked.len(),
        3,
        "none of a kind leaves the others to ask about"
    );
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(counters_on(&s, theirs, &named("oil")), 3);
}

/// Rule 701.10e: doubling the number of each kind of counter a player has
/// gives them as many more of each, which effects on getting counters apply
/// to: poison they can't get stays as it is, and a kind they have none of
/// stays at none. Of one kind, only that one.
#[test]
fn rule_701_10e_doubling_the_counters_a_player_has() {
    let doubled = |counter| Effect::DoublePlayerCounters {
        player: PlayerRef::Target(0),
        counter,
    };
    let mut s = Scenario::new()
        .permanent(P0, counter_watcher("Mine"))
        .build();
    s.player_mut(P1).set_poison(2);
    s.player_mut(P1).set_counter(CounterKind::energy(), 3);
    s.player_mut(P0).set_counter(CounterKind::energy(), 5);
    let after = cast_poison_spell(&s, doubled(None));
    assert_eq!(
        (after.player(P1).poison(), after.player(P1).energy()),
        (4, 6)
    );
    assert_eq!(after.player(P1).counters.len(), 2);
    assert_eq!(after.player(P0).energy(), 5, "only that player's");
    let after = resolve_all(&after);
    assert_eq!(after.player(P0).life, 25, "P0 put two and three counters");
    let one_kind = cast_poison_spell(&s, doubled(Some(CounterKind::energy())));
    assert_eq!(one_kind.player(P1).poison(), 2);
    assert_eq!(one_kind.player(P1).energy(), 6);
    // "That many plus one", and "you can't get poison counters".
    let effects = CardDefinition::enchantment(OracleId::new("test-effects"), "Test Effects", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_get_counters(
            Who::You,
            Some(CounterKind::poison()),
        )))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put_on_players(None, Who::Any, Who::You),
            instead: Instead::Plus(Amount::Fixed(1)),
        }));
    let s = Scenario::new().permanent(P1, effects).add_to(&s);
    let s = cast_poison_spell(&s, doubled(None));
    assert_eq!((s.player(P1).poison(), s.player(P1).energy()), (2, 7));
}

/// Rules 122.1 / 107.3a: "remove X counters from an artifact or creature you
/// control": of any kinds, all from one object. The choice says so in words
/// and in `one_object`, and once X is announced lists only what has enough.
#[test]
fn rule_122_1_removing_x_counters_from_one_object_as_a_cost() {
    let plus = CounterKind::PlusOnePlusOne;
    let refinery = CardDefinition::enchantment(OracleId::new("test-refinery"), "Refinery", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::remove_counters_from_one(
                ObjectFilter::creature().you_control(),
                None,
                Amount::X,
            )],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, refinery)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .counters(P0, &GRIZZLY_BEARS, plus.clone(), 2)
        .counters(P0, &GRIZZLY_BEARS, named("oil"), 1)
        .counters(P0, &BEAR_CUB, plus.clone(), 1)
        .counters(P1, &SIEGE_WURM, plus.clone(), 5)
        .build();
    let refinery = s.find_on_battlefield_named(P0, "Refinery").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let choice = |x| queries::abilities(&s, refinery, x)[0].costs[0].clone();
    let holders = |c: &queries::CostChoice| {
        let mut ids: Vec<ObjectId> = c.counters.iter().map(|(id, ..)| *id).collect();
        ids.dedup();
        ids
    };
    let any = choice(None);
    assert_eq!(any.kind, queries::CostChoiceKind::RemoveCountersX);
    assert!(any.one_object);
    assert_eq!(any.prompt, "Remove X counters from a creature you control");
    assert_eq!(holders(&any), [bears, cub]);
    let two = choice(Some(2));
    assert_eq!(two.kind, queries::CostChoiceKind::RemoveCounters);
    assert!(two.one_object);
    assert_eq!(two.prompt, "Remove 2 counters from a creature you control");
    assert_eq!(holders(&two), [bears], "the other has too few");
    let pay = |counters, x| activate_x(&s, P0, refinery, 0, vec![], removing(counters), x);
    let (one, oil) = ((bears, plus.clone(), 1), (bears, named("oil"), 1));
    let refused = [
        (vec![one.clone(), (cub, plus.clone(), 1)], 2),
        (vec![(theirs, plus.clone(), 2)], 2),
        (vec![one.clone()], 2),
        (vec![(bears, plus.clone(), 3)], 3),
    ];
    for (counters, x) in refused {
        let err = pay(counters.clone(), x).unwrap_err();
        assert!(
            matches!(err, InvalidAction::CannotPayCost { .. }),
            "{counters:?}: {err:?}"
        );
    }
    let s2 = pay(vec![one, oil], 2).unwrap();
    assert_eq!(counters_on(&s2, bears, &plus), 1);
    assert_eq!(counters_on(&s2, bears, &named("oil")), 0);
    assert_eq!(resolve_top(&s2).player(P0).life, 22);
    assert!(pay(vec![], 0).is_ok(), "X can be 0");
}

/// Rules 122.6 / 614.1c: "enters with a counter on it for each kind of
/// counter on this": one of each kind, whatever their number, on the objects
/// the filter names, and only while this has any.
#[test]
fn others_enter_with_a_counter_of_each_kind_this_has() {
    let lord = || {
        CardDefinition::creature(
            OracleId::new("test-lord"),
            "Test Lord",
            "{G}",
            &["Bear"],
            5,
            5,
        )
        .with_ability(Ability::Static(
            StaticAbility::EntersWithEachKindOfCounter {
                filter: ObjectFilter::permanent()
                    .subtype("Bear")
                    .you_control()
                    .other(),
            },
        ))
    };
    let trample = || CounterKind::Named("trample".into());
    let scene = || {
        Scenario::new()
            .permanent(P0, lord())
            .hand(P0, &[BEAR_CUB, LLANOWAR_ELVES])
            .mana(P0, ManaType::Green, 3)
    };
    let s = scene()
        .counters(P0, &OracleId::new("test-lord"), trample(), 1)
        .counters(
            P0,
            &OracleId::new("test-lord"),
            CounterKind::PlusOnePlusOne,
            3,
        )
        .build();
    let cub = play(&s, P0, &BEAR_CUB, vec![]);
    let id = bf(&cub, P0, &BEAR_CUB);
    let o = cub.object(id).unwrap();
    assert_eq!(
        (
            o.counter(&trample()),
            o.counter(&CounterKind::PlusOnePlusOne)
        ),
        (1, 1)
    );
    let elves = play(&s, P0, &LLANOWAR_ELVES, vec![]);
    let id = bf(&elves, P0, &LLANOWAR_ELVES);
    assert!(elves.object(id).unwrap().counters.is_empty(), "not a Bear");
    let bare = play(&scene().build(), P0, &BEAR_CUB, vec![]);
    let id = bf(&bare, P0, &BEAR_CUB);
    assert!(bare.object(id).unwrap().counters.is_empty());
}

/// An exception to rule 122.2: "counters remain on this creature as it moves
/// to any zone other than a player's hand or library". They stay on the card
/// in the graveyard, in exile, on the stack and back on the battlefield,
/// without being put there, so nothing doubles them.
#[test]
fn counters_remain_on_an_object_that_says_so() {
    let grave = CardDefinition::creature(
        OracleId::new("test-walking-grave"),
        "Walking Grave",
        "{0}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CountersRemain {
        except: vec![FilterZone::Hand, FilterZone::Library],
    }));
    let creatures = || Objects::Matching(ObjectFilter::creature());
    let returned = |from: ObjectFilter| Effect::put_onto_battlefield(Objects::Matching(from));
    let s = [
        ("Bury", Effect::Destroy(creatures())),
        ("Banish", Effect::exile(creatures())),
        (
            "Raise",
            returned(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
        ),
        ("Bounce", Effect::ReturnToHand(creatures())),
        ("Recall", returned(ObjectFilter::card_in_exile())),
    ]
    .into_iter()
    .fold(Scenario::new(), |s, (name, effect)| {
        let id = OracleId::new(format!("test-{name}"));
        s.card_in_hand(
            P0,
            CardDefinition::instant(id, name, "{0}").spell(vec![], effect),
        )
    });
    let doubler = CardDefinition::enchantment(OracleId::new("test-doubler"), "Doubler", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(ObjectFilter::permanent(), None, Who::Any),
            instead: Instead::Double,
        }));
    let mut s = s.permanent(P0, grave).permanent(P0, doubler).build();
    let id = s.find_on_battlefield_named(P0, "Walking Grave").unwrap();
    for (kind, n) in [
        (CounterKind::PlusOnePlusOne, 2),
        (CounterKind::Named("charge".into()), 1),
    ] {
        s.object_mut(id).unwrap().counters.insert(kind, n);
    }
    let go = |s: &GameState, names: &[&str]| {
        names.iter().fold(s.clone(), |s, name| {
            let card = s.find_in_hand_named(P0, name).unwrap();
            resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
        })
    };
    let counters = |s: &GameState| {
        let o = s
            .objects
            .values()
            .find(|o| o.card.name == "Walking Grave")
            .unwrap();
        (
            o.zone,
            o.counter(&CounterKind::PlusOnePlusOne),
            o.counter(&CounterKind::Named("charge".into())),
        )
    };
    assert_eq!(counters(&go(&s, &["Bury"])), (Zone::Graveyard(P0), 2, 1));
    assert_eq!(counters(&go(&s, &["Banish"])), (Zone::Exile, 2, 1));
    assert_eq!(
        counters(&go(&s, &["Bury", "Raise"])),
        (Zone::Battlefield, 2, 1)
    );
    assert_eq!(
        counters(&go(&s, &["Banish", "Recall", "Bury"])),
        (Zone::Graveyard(P0), 2, 1)
    );
    assert_eq!(counters(&go(&s, &["Bounce"])), (Zone::Hand(P0), 0, 0));
    // A client is told of those outside the battlefield; a permanent's are
    // in its own view, and a card without any isn't listed.
    let shown = |s: &GameState| -> Vec<(ObjectId, Vec<(String, u32)>)> {
        queries::turn_view_for(s, Some(P1))
            .card_counters
            .into_iter()
            .map(|v| {
                let each = v.counters.into_iter().map(|c| (c.label, c.count));
                (v.id, each.collect())
            })
            .collect()
    };
    let kept = vec![("+1/+1".to_string(), 2), ("charge".to_string(), 1)];
    let buried = go(&s, &["Bury"]);
    assert_eq!(
        shown(&buried),
        [(buried.players[0].graveyard[0], kept.clone())]
    );
    let banished = go(&s, &["Banish"]);
    assert_eq!(shown(&banished), [(banished.exile[0], kept)]);
    assert_eq!(shown(&s), []);
    assert_eq!(shown(&go(&s, &["Bury", "Raise"])), []);
    assert_eq!(shown(&go(&s, &["Bounce"])), []);
}

/// Rules 122.6 / 608.2d: "for each permanent, choose a counter on it. You
/// may put an additional counter of that kind on that permanent" (The Caves
/// of Androzani): asked for each one with a counter, even of one kind, with
/// "no counter" among the answers.
#[test]
fn each_permanent_may_get_another_of_a_kind_it_has() {
    let oil = CounterKind::Named("oil".into());
    let caves = CardDefinition::sorcery(OracleId::new("test-caves"), "Caves", "{0}").spell(
        vec![],
        Effect::may_put_another_counter_of_chosen_kind(
            Objects::Matching(ObjectFilter::permanent()),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, oil.clone(), 2)
        .counters(P1, &GRIZZLY_BEARS, oil.clone(), 1)
        .card_in_hand(P0, caves)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand_named(P0, "Caves").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let asked = |s: &GameState| match s.pending.clone() {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::CounterKind { object, .. },
        }) => object,
        other => panic!("a counter kind to choose: {other:?}"),
    };
    assert_eq!(asked(&s), cub);
    assert_prompt_from_catalog("another counter", &s);
    let labels = queries::choice_labels(&s);
    assert_eq!(labels.last().unwrap(), "No counter");
    let pick = labels.iter().position(|l| l == "oil").unwrap();
    let s = option(&s, P0, pick);
    assert_eq!(asked(&s), bears);
    assert_eq!(queries::choice_labels(&s), ["oil", "No counter"]);
    let declined = option(&s, P0, 1);
    assert!(declined.pending.is_none());
    assert_eq!(declined.object(bears).unwrap().counter(&oil), 1);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let count = |id| s.object(id).unwrap().counter(&oil);
    assert_eq!((count(cub), count(bears)), (3, 2));
}

/// "Counters remain on this as it moves to any zone other than a player's
/// hand or library."
fn immortal() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-immortal"),
        "Immortal",
        "{0}",
        &["Human"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CountersRemain {
        except: vec![FilterZone::Hand, FilterZone::Library],
    }))
}

/// An instant for {0} that does `effect` to target object.
fn to_target(name: &str, target: ObjectFilter, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}")
        .spell(vec![TargetSpec::object(target)], effect)
}

/// Rule 122.2, with an ability that says otherwise: every counter stays on
/// the object from zone to zone (battlefield, graveyard, stack, battlefield,
/// exile), without being put on it (Doubling Season doubles nothing), and
/// counts there (122.1a-b); a hand takes them away.
#[test]
fn rule_122_2_counters_that_remain_as_the_object_changes_zones() {
    let any = |zone| ObjectFilter::in_zone(zone);
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .permanent(P0, immortal())
        .card_in_hand(
            P0,
            to_target(
                "Slay",
                ObjectFilter::creature(),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .card_in_hand(
            P0,
            to_target(
                "Recast",
                ObjectFilter::card_in_graveyard(),
                Effect::MayPlay {
                    what: Objects::Target(0),
                    choose: None,
                    until: effect::PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
            ),
        )
        .card_in_hand(
            P0,
            to_target(
                "Banish",
                ObjectFilter::creature(),
                Effect::exile(Objects::Target(0)),
            ),
        )
        .card_in_hand(
            P0,
            to_target(
                "Recall",
                any(FilterZone::Exile),
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .build();
    let id = s.find_on_battlefield_named(P0, "Immortal").unwrap();
    let mut s = s;
    let menace = CounterKind::Named("menace".into());
    let on = |s: &mut GameState, id: ObjectId| {
        let o = s.objects.get_mut(&id).unwrap();
        o.counters.insert(CounterKind::PlusOnePlusOne, 2);
        o.counters.insert(CounterKind::Named("menace".into()), 1);
    };
    on(&mut s, id);
    let has = |s: &GameState, id: ObjectId| {
        let o = s.object(id).unwrap();
        assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 2);
        assert_eq!(o.counter(&menace), 1);
        assert_eq!(s.power(id), Some(5));
        assert!(s.has_keyword(id, Keyword::Menace));
    };
    has(&s, id);
    let use_on = |s: &GameState, name: &str, id: ObjectId| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let target = vec![Target::Object(id)];
        resolve_top(&cast_from(s, P0, card, target, Payment::default()).unwrap())
    };
    let find = |s: &GameState, zone: &[ObjectId]| {
        *zone
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == "Immortal")
            .unwrap()
    };
    let s = use_on(&s, "Slay", id);
    let id = find(&s, &s.player(P0).graveyard);
    has(&s, id);
    let s = use_on(&s, "Recast", id);
    let s = cast_from(&s, P0, id, vec![], Payment::default()).unwrap();
    has(&s, s.stack[0].source_object());
    let s = resolve_top(&s);
    let id = s.find_on_battlefield_named(P0, "Immortal").unwrap();
    has(&s, id);
    let s = use_on(&s, "Banish", id);
    let id = find(&s, &s.exile);
    has(&s, id);
    let s = use_on(&s, "Recall", id);
    let id = s.find_in_hand_named(P0, "Immortal").unwrap();
    assert!(s.object(id).unwrap().counters.is_empty());
}

/// Rule 122.2: the ability counts where the object leaves: with Humility on
/// the battlefield it has none there, so its counters are gone; also when
/// they leave together (as it last existed).
#[test]
fn rule_122_2_counters_dont_remain_without_the_ability() {
    let wipe = CardDefinition::instant(OracleId::new("wipe"), "Wipe", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
    );
    for humility in [false, true] {
        let mut scenario = Scenario::new()
            .permanent(P0, immortal())
            .card_in_hand(P0, wipe.clone());
        if humility {
            scenario = scenario.battlefield(P1, &[HUMILITY]);
        }
        let mut s = scenario.build();
        let id = s.find_on_battlefield_named(P0, "Immortal").unwrap();
        s.objects
            .get_mut(&id)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, 2);
        let card = s.find_in_hand_named(P0, "Wipe").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let id = *s
            .player(P0)
            .graveyard
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == "Immortal")
            .unwrap();
        let left = s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
        assert_eq!(left, if humility { 0 } else { 2 });
    }
}

/// Rule 122.1: "target player loses all counters. [Do something] for each
/// counter removed this way": how many the player lost of every kind.
#[test]
fn how_many_counters_a_player_lost() {
    let spell = CardDefinition::sorcery(OracleId::new("test-purge"), "Test Purge", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::LoseAllCounters(PlayerRef::Target(0)).named("removed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("removed"),
            },
        ]),
    );
    let mut s = Scenario::new().card_in_hand(P0, spell).build();
    s.player_mut(P1).set_energy(3);
    s.player_mut(P1).set_poison(2);
    let card = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!((s.player(P1).energy(), s.player(P1).poison()), (0, 0));
    assert_eq!(s.player(P0).life, 25);
}

fn named_counter(name: &str) -> CounterKind {
    CounterKind::Named(name.into())
}

/// A free sorcery with this effect, resolving.
fn resolving(s: Scenario, targets: Vec<TargetSpec>, effect: Effect, at: &[&OracleId]) -> GameState {
    let spell =
        CardDefinition::sorcery(OracleId::new("test-spell"), "Spell", "{0}").spell(targets, effect);
    let s = s.card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let targets = at.iter().map(|c| Target::Object(bf(&s, P0, c))).collect();
    let action = GameAction::cast(P0, card).targets(targets).build();
    resolve_top(&act(&s, action))
}

/// Rules 122.1 / 608.2d: "choose a counter on [an object]. Put a counter of
/// that kind on [others]": one kind is chosen, each of them gets one, and "if
/// it doesn't have a counter of that kind" leaves out those that do.
#[test]
fn a_counter_of_a_chosen_kind_is_put_on_others() {
    let board = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT, LLANOWAR_ELVES])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
            .counters(P0, &BEAR_CUB, named_counter("charge"), 1)
            .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
    };
    for (lacking, giant) in [(true, 1), (false, 2)] {
        let s = resolving(
            board(),
            vec![TargetSpec::creature()],
            Effect::CounterOfChosenKind {
                on: Objects::Target(0),
                onto: Objects::Matching(ObjectFilter::creature().other_than(Objects::Target(0))),
                only_if_lacking: lacking,
            },
            &[&BEAR_CUB],
        );
        let Some(Decision::EffectChoice {
            choice: EffectChoice::CounterKind { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("{:?}", s.pending)
        };
        let which = |k: &CounterKind| options.iter().position(|o| o == k).unwrap();
        let plus = option(&s, P0, which(&CounterKind::PlusOnePlusOne));
        let has = |s: &GameState, c: &OracleId, k: &CounterKind| {
            s.object(bf(s, P0, c)).unwrap().counter(k)
        };
        let one = CounterKind::PlusOnePlusOne;
        assert_eq!(has(&plus, &HILL_GIANT, &one), giant);
        assert_eq!(has(&plus, &LLANOWAR_ELVES, &one), 1);
        assert_eq!(has(&plus, &BEAR_CUB, &one), 2);
        let charge = option(&s, P0, which(&named_counter("charge")));
        assert_eq!(has(&charge, &HILL_GIANT, &named_counter("charge")), 1);
        assert_eq!(has(&charge, &HILL_GIANT, &one), 1);
    }
}

/// Rules 122.1 / 608.2d: "for each kind of counter on permanents you control,
/// you may put your choice of a +1/+1 counter or a counter of that kind on
/// this creature": one decision for each kind, however many have it, and none
/// for the opponent's.
#[test]
fn a_choice_for_each_kind_of_counter() {
    let s = resolving(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT, LLANOWAR_ELVES])
            .counters(P0, &BEAR_CUB, named_counter("charge"), 3)
            .counters(P0, &HILL_GIANT, named_counter("charge"), 1)
            .counters(P0, &HILL_GIANT, named_counter("shield"), 1)
            .battlefield(P1, &[BEAR_CUB])
            .counters(P1, &BEAR_CUB, named_counter("stun"), 1),
        vec![TargetSpec::creature()],
        Effect::MayCounterForEachKindAmong {
            among: ObjectFilter::permanent().you_control(),
            onto: Objects::Target(0),
            or: CounterKind::PlusOnePlusOne,
        },
        &[&LLANOWAR_ELVES],
    );
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let total =
        |s: &GameState| -> u32 { s.object(elves).unwrap().counters.values().copied().sum() };
    // Every way through: for each of the two kinds, no counter, a +1/+1
    // counter or one of that kind.
    let mut open = vec![s.clone()];
    let mut ends = vec![];
    while let Some(s) = open.pop() {
        match s.pending {
            None => ends.push(total(&s)),
            Some(_) => open.extend((0..2).map(|i| option(&s, P0, i))),
        }
    }
    ends.sort();
    assert_eq!(ends, [0, 1, 1, 1, 1, 2, 2, 2, 2]);
}

/// Rules 109.2 / 400.7: an ability that triggers on its own source leaving
/// too ("whenever you sacrifice a creature") finds the card it became, but
/// "this creature" isn't that card: it gets no counter and no bonus in the
/// graveyard, nor in exile.
#[test]
fn a_creature_that_left_gets_no_counter_from_its_own_leaving() {
    let grows = |to: FilterZone, together: bool| {
        let left = EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Battlefield)
            .to(to)
            .object(ObjectFilter::creature());
        let trigger = if together {
            Trigger::OneOrMore(left)
        } else {
            Trigger::On(left)
        };
        CardDefinition::creature(OracleId::new("grower"), "Grower", "{0}", &["Imp"], 1, 1)
            .with_ability(Ability::triggered(
                trigger,
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(1),
                    Effect::pump_self(2, 0),
                ]),
            ))
    };
    let removal = |effect: Effect| {
        CardDefinition::instant(OracleId::new("removal"), "Removal", "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let destroy = Effect::Destroy(Objects::Target(0));
    let exile = Effect::exile(Objects::Target(0));
    for (to, effect) in [(FilterZone::Graveyard, destroy), (FilterZone::Exile, exile)] {
        for together in [false, true] {
            let s = Scenario::new()
                .permanent(P0, grows(to, together))
                .battlefield(P0, &[BEAR_CUB])
                .card_in_hand(P0, removal(effect.clone()))
                .card_in_hand(P0, removal(effect.clone()))
                .build();
            let grower = s.battlefield[0];
            let remove = |s: &GameState, id: ObjectId| {
                let spell = s.player(P0).hand[0];
                let s = cast_from(s, P0, spell, vec![Target::Object(id)], Payment::default());
                let s = resolve_top(&s.unwrap());
                assert_eq!(s.stack.len(), 1, "it triggered");
                resolve_top(&s)
            };
            let s = remove(&s, bf(&s, P0, &BEAR_CUB));
            assert_eq!(s.power(grower), Some(4));
            let s = remove(&s, grower);
            let card = s
                .objects
                .values()
                .find(|o| o.card.name == "Grower")
                .unwrap();
            assert!(card.counters.is_empty(), "{to:?}: {:?}", card.counters);
            assert_eq!(s.power(card.id), Some(1));
        }
    }
}
