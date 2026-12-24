//! Cumulative upkeep (rule 702.24).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn ager(abilities: Vec<Ability>) -> CardDefinition {
    abilities.into_iter().fold(
        CardDefinition::creature(
            OracleId::new("test-ager"),
            "Test Ager",
            "{0}",
            &["Elder"],
            2,
            2,
        ),
        |c, a| c.with_ability(a),
    )
}

fn age(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::age())
}

/// The Test Ager on P0's battlefield in turn 1's main phase (with
/// `hand` cards in P0's hand), played to turn `turn`'s upkeep with the
/// first cumulative upkeep trigger on the stack, and `mana` red mana.
fn at_upkeep(card: CardDefinition, turn: u32, hand: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .permanent(P0, card)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .unknown_hand(P0, hand)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Ager").unwrap();
    let s = advance_until(&s, |s| s.turn.number == turn && !s.stack.is_empty());
    (s, id)
}

fn with_mana(s: &GameState, kind: ManaType, n: u32) -> GameState {
    Scenario::new().mana(P0, kind, n).add_to(s)
}

/// Rules 702.24a / 603.4: "Cumulative upkeep {1}": each upkeep an age
/// counter goes on first, then the cost is paid once for each (one, then
/// two); not paying sacrifices it.
#[test]
fn rule_702_24a_the_cost_grows_with_the_age_counters() {
    let (s, id) = at_upkeep(ager(vec![Ability::cumulative_upkeep("{1}")]), 3, 0);
    let s = resolve_top(&with_mana(&s, ManaType::Red, 1));
    assert_eq!(age(&s, id), 1, "the counter goes on before paying");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::PayCost { mana, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(mana.mana_value(), 1);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&with_mana(&s, ManaType::Red, 1));
    assert_eq!(age(&s, id), 2);
    // Rule 702.24a: partial payments aren't allowed.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one mana doesn't pay for two counters"
    );
    let s = pay(&s, P0, None);
    assert!(s.object(id).is_none(), "not paid: sacrificed");
}

/// Rule 702.24a: "Cumulative upkeep {W} or {U}": each age counter's
/// choice is made separately: with two counters, {W}{U} pays.
#[test]
fn rule_702_24a_each_counters_choice_is_separate() {
    let s = Scenario::new()
        .permanent(P0, ager(vec![Ability::cumulative_upkeep("{W/U}")]))
        .counters(P0, &OracleId::new("test-ager"), CounterKind::age(), 1)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Ager").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = with_mana(&with_mana(&s, ManaType::White, 1), ManaType::Blue, 1);
    let s = resolve_top(&s);
    assert_eq!(age(&s, id), 2);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rule 702.24b: two instances trigger separately, and each counts every
/// age counter as it resolves: the first pays for one, the second for two.
#[test]
fn rule_702_24b_each_instance_counts_every_age_counter() {
    let pay_life = || {
        Ability::cumulative_upkeep_with(
            ResolutionCost::Life {
                amount: Amount::Fixed(1),
            },
            "Cumulative upkeep—Pay 1 life.",
        )
    };
    let (s, id) = at_upkeep(ager(vec![pay_life(), pay_life()]), 3, 0);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&s);
    assert_eq!(age(&s, id), 2);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 17, "2 more for two counters");
}

/// Rules 702.24a / 118.1 / 118.3: non-mana costs: a discard for each
/// counter; an action ("an opponent gains 1 life") for each; and a cost
/// that can't be paid (no creature to sacrifice) sacrifices it.
#[test]
fn rule_702_24a_other_costs() {
    let discard = ager(vec![Ability::cumulative_upkeep_with(
        ResolutionCost::Discard { count: 1 },
        "Cumulative upkeep—Discard a card.",
    )]);
    let (s, id) = at_upkeep(discard, 3, 2);
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0]]);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).hand.len(), 1);

    let gift = ager(vec![Ability::cumulative_upkeep_with(
        ResolutionCost::Perform {
            effect: Box::new(Effect::GainLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            }),
            payable: None,
        },
        "Cumulative upkeep—An opponent gains 1 life.",
    )]);
    let s = Scenario::new()
        .permanent(P0, gift)
        .counters(P0, &OracleId::new("test-ager"), CounterKind::age(), 1)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Ager").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_prompt_readable("an action as a cost", &s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 22, "once for each of two counters");
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));

    let gorger = ager(vec![Ability::cumulative_upkeep_with(
        ResolutionCost::Sacrifice {
            filter: ObjectFilter::creature().other(),
        },
        "Cumulative upkeep—Sacrifice a creature.",
    )]);
    let (s, id) = at_upkeep(gorger, 3, 0);
    let s = resolve_top(&s);
    assert!(
        s.object(id).is_none(),
        "no other creature: it can't be paid"
    );
}

/// Rule 702.24a: "whenever you pay this enchantment's cumulative upkeep":
/// the payment is an event (`EventKind::CumulativeUpkeepPaid`), its trigger
/// a separate ability; not paying doesn't trigger it.
#[test]
fn rule_702_24a_paying_cumulative_upkeep_is_an_event() {
    let card = ager(vec![
        Ability::cumulative_upkeep("{1}"),
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CumulativeUpkeepPaid)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Whenever you pay this creature's cumulative upkeep, you gain 3 life."),
    ]);
    let (s, _) = at_upkeep(card, 3, 0);
    let s = resolve_top(&with_mana(&s, ManaType::Red, 1));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 603.2 / 702.24a: "Whenever this creature's cumulative upkeep is
/// paid, it gets +1/+0 until end of turn for each {B} or {R} spent this
/// way": the trigger reads the mana its event spent ({R} and {G}: +1/+0).
#[test]
fn rule_702_24a_a_trigger_reads_the_mana_the_payment_spent() {
    let fallen = ager(vec![
        Ability::cumulative_upkeep("{1}"),
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CumulativeUpkeepPaid)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::EventManaSpent(ManaSpent::OfTypes(vec![
                    ManaType::Black,
                    ManaType::Red,
                ])),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature's cumulative upkeep is paid, it gets +1/+0."),
    ]);
    let s = Scenario::new()
        .permanent(P0, fallen)
        .counters(P0, &OracleId::new("test-ager"), CounterKind::age(), 1)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Ager").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = with_mana(&with_mana(&s, ManaType::Red, 1), ManaType::Green, 1);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(id), Some(3));
}

/// Rules 702.24a / 404.1 / 118.3: "Cumulative upkeep—Put two cards from a
/// single graveyard on the bottom of their owner's library": the two
/// chosen share an owner (one from each graveyard can't be chosen), and
/// 401.4: their owner arranges them; with no graveyard holding two cards
/// it can't be paid.
#[test]
fn rule_702_24a_two_cards_from_a_single_graveyard() {
    let half = |gy: ObjectFilter| Amount::Half {
        of: Box::new(Amount::Aggregate {
            over: Objects::Matching(gy),
            what: Aggregate::Count,
        }),
        round_up: false,
    };
    let grunt = ager(vec![Ability::cumulative_upkeep_with(
        ResolutionCost::Perform {
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_graveyard(),
                    count: Amount::Fixed(2),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![Together::SameOwner],
                }
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::BottomArrangedByOwner,
                },
            ])),
            payable: Some(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(half(ObjectFilter::card_in_graveyard().you_own())),
                    Box::new(Amount::Minus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::age()),
                        }),
                        Box::new(half(
                            ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                        )),
                    )),
                ),
                n: 0,
            }),
        },
        "Cumulative upkeep—Put two cards from a single graveyard on the bottom of their owner's library.",
    )]);
    let setup = |p1_graveyard: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, grunt.clone())
            .graveyard(P0, &[FOREST])
            .graveyard(P1, p1_graveyard)
            .step(Step::PrecombatMain)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let id = s.find_on_battlefield_named(P0, "Test Ager").unwrap();
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        (resolve_top(&s), id)
    };
    let (s, id) = setup(&[GRIZZLY_BEARS, HILL_GIANT]);
    let s = option(&s, P0, 0);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest, bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not from two graveyards"
    );
    let s = choose(&s, P0, vec![bears, giant]);
    // Rule 401.4: their owner arranges them.
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("P1 orders their cards: {:?}", s.pending);
    };
    let s = choose(&s, P1, cards);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(
        s.player(P1).library.len(),
        11,
        "10, one drawn, two put back"
    );
    // One card in each graveyard: no pair, so it's sacrificed.
    let (s, id) = setup(&[GRIZZLY_BEARS]);
    let s = match &s.pending {
        Some(_) => option(&s, P0, 0),
        None => s,
    };
    assert!(s.object(id).is_none());
}

/// Rules 702.24a / 106.6: "when a player doesn't pay this enchantment's
/// cumulative upkeep": triggers as they decline, or can't pay, and not when
/// they pay; it's about that player, and reads the age counters it had
/// (608.2h), the enchantment being gone.
#[test]
fn rule_702_24a_not_paying_cumulative_upkeep_is_an_event() {
    let card = ager(vec![
        Ability::cumulative_upkeep("{1}"),
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CumulativeUpkeepUnpaid)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Scaled(Box::new(Amount::age_counters()), 3),
            },
        )
        .with_text("When a player doesn't pay this creature's cumulative upkeep, that player loses 3 life for each age counter on it."),
    ]);
    let (s, id) = at_upkeep(card, 3, 0);
    let paid = resolve_top(&with_mana(&s, ManaType::Red, 1));
    let paid = pay(&paid, P0, Some(Payment::from_pool()));
    assert!(paid.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(id).is_none(), "sacrificed first");
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
}

/// Rule 106.6: "spend this mana only to pay cumulative upkeep costs": it
/// pays one, and nothing else, another cost paid as an ability resolves
/// included.
#[test]
fn rule_106_6_mana_only_for_cumulative_upkeep() {
    let source = CardDefinition::artifact(OracleId::new("test-fund"), "Test Fund", "{0}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                    restriction: Some(mtg_engine::mana::ManaRestriction::only_cumulative_upkeep()),
                    rider: None,
                    persistent: false,
                },
            )
        }));
    let start = |ability: Ability, red: u32| {
        let s = Scenario::new()
            .permanent(P0, ager(vec![ability]))
            .permanent(P0, source.clone())
            .hand(P0, &[MIND_STONE])
            .step(Step::PrecombatMain)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        let fund = s.find_on_battlefield_named(P0, "Test Fund").unwrap();
        (resolve_top(&with_mana(&s, ManaType::Red, red)), fund)
    };
    let answer = |s: &GameState, fund: ObjectId| {
        apply(
            s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::tap(&[fund])),
            },
            &ApplyFlags::NONE,
        )
    };
    let (s, fund) = start(Ability::cumulative_upkeep("{1}"), 0);
    // The client's search for mana finds it.
    let auto = mtg_engine::queries::auto_payment(
        &s,
        &GameAction::PayCost {
            player: P0,
            payment: Some(Payment::default()),
        },
    );
    assert!(auto.is_ok(), "{auto:?}");
    let paid = answer(&s, fund).unwrap();
    assert!(paid.find_on_battlefield_named(P0, "Test Ager").is_some());
    let other = |mana: &str| {
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse(mana).unwrap(),
                    life: 0,
                },
                then: Some(Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may pay that.")
    };
    let (s, fund) = start(other("{1}"), 0);
    assert!(answer(&s, fund).is_err(), "not a cumulative upkeep cost");
    // Rules 106.6 / 107.3: nor an {X}: the mana isn't part of it and stays.
    let (s, fund) = start(other("{X}"), 2);
    let s = answer(&s, fund).unwrap();
    assert_eq!(s.player(P0).life, 22, "X is 2");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Rule 702.24a: "that doesn't have cumulative upkeep" sees the keyword
/// whatever its cost, and no other upkeep trigger.
#[test]
fn a_filter_tells_who_has_cumulative_upkeep() {
    let has = ObjectFilter::creature().with_keyword_ability(KeywordAbility::CumulativeUpkeep, true);
    let other = Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{1}").unwrap(),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
        },
    );
    for (ability, expected) in [
        (Ability::cumulative_upkeep("{1}{U}"), true),
        (
            Ability::cumulative_upkeep_with(
                ResolutionCost::Life { amount: 1.into() },
                "Cumulative upkeep—Pay 1 life.",
            ),
            true,
        ),
        (other, false),
    ] {
        let s = Scenario::new().permanent(P0, ager(vec![ability])).build();
        let id = s.find_on_battlefield_named(P0, "Test Ager").unwrap();
        let count = Amount::Aggregate {
            over: Objects::Matching(has.clone()),
            what: Aggregate::Count,
        };
        assert_eq!(s.evaluate_amount(&count, P0, Some(id)), i32::from(expected));
    }
}
