//! Energy (rules 107.14, 122.1): counters a player gets ("you get {E}{E}")
//! and pays ("Pay {E}": removing that many), as an activation cost, a cost
//! paid as an effect resolves ("you may pay {E}{E}", "pay any amount of
//! {E}"), and an effect; and the effects that count, add to or remove a
//! player's counters of every kind (proliferate 701.34a, "another counter of
//! each kind", "whenever you get one or more {E}", 122.6).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

fn energy_card(name: &str, ability: Ability) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}")
        .with_ability(ability)
}

fn sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

fn cast_named(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, targets, Payment::from_pool()).unwrap())
}

/// Rules 107.14 / 122.1 / 122.6: "you get {E}{E}" puts two energy counters
/// on you, kept between steps and turns (not mana, 106.4), and shown with
/// your counters in the turn view.
#[test]
fn rule_107_14_you_get_energy_counters_and_keep_them() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            sorcery("Charge", vec![], Effect::energy(PlayerRef::Controller, 2)),
        )
        .build();
    let s = cast_named(&s, "Charge", vec![]);
    assert_eq!(s.player(P0).energy(), 2);
    assert_eq!(s.player(P1).energy(), 0);
    let view = queries::turn_view(&s);
    assert_eq!(view.player_counters.len(), 1);
    assert_eq!(view.player_counters[0].player, P0);
    assert_eq!(view.player_counters[0].label, "energy");
    assert_eq!(view.player_counters[0].count, 2);
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).energy(), 2, "energy doesn't empty");
}

/// Rules 107.14 / 118.3 / 602.2b: "Pay {E}{E}: ..." can be activated only
/// with two energy counters, and paying removes them.
#[test]
fn rule_107_14_paying_energy_as_an_activation_cost() {
    let battery = energy_card(
        "Battery",
        Ability::activated(vec![Cost::PayEnergy(2)], vec![], Effect::gain_life(3)),
    );
    let mut s = Scenario::new().permanent(P0, battery).build();
    let id = s.find_on_battlefield_named(P0, "Battery").unwrap();
    s.player_mut(P0).set_energy(1);
    assert!(activate(&s, P0, id, 0, vec![], Payment::default()).is_err());
    assert!(!queries::can_activate(&s, P0, id, 0));
    s.player_mut(P0).set_energy(3);
    assert!(queries::can_activate(&s, P0, id, 0));
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).energy(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 107.14 / 605.1a: "{T}, Pay {E}: Add one mana of any color" is a
/// mana ability: it pays for a spell only while its controller has energy,
/// and the payment the client is offered spends it.
#[test]
fn rule_107_14_a_mana_ability_that_costs_energy() {
    let hub = energy_card(
        "Hub",
        Ability::mana_ability(
            vec![Cost::Tap, Cost::PayEnergy(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ],
                count: 1,
            }),
        ),
    );
    let mut s = Scenario::new()
        .permanent(P0, hub)
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let card = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let action = GameAction::cast(P0, card).build();
    assert!(queries::auto_payment(&s, &action).is_err(), "no energy");
    assert!(!queries::can_cast(&s, card, false, None));
    s.player_mut(P0).set_energy(1);
    assert!(queries::can_cast(&s, card, false, None));
    let paid = queries::auto_payment(&s, &action).expect("the hub pays");
    let s = act(&s, paid);
    assert_eq!(s.player(P0).energy(), 0);
    assert_eq!(s.stack.len(), 1);
}

fn thriving(cost: ResolutionCost, otherwise: Option<Effect>) -> CardDefinition {
    sorcery(
        "Thrive",
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost,
            then: Some(Box::new(Effect::gain_life(5))),
            otherwise: otherwise.map(Box::new),
        },
    )
}

/// Rules 107.14 / 118.12 / 118.3: "you may pay {E}{E}. If you do, ...":
/// paying removes them and the rest happens; declining doesn't; with too
/// little energy there's nothing to decide.
#[test]
fn rule_118_12_you_may_pay_energy_as_it_resolves() {
    let energy = || ResolutionCost::Energy {
        amount: Amount::Fixed(2),
    };
    let mut s = Scenario::new()
        .card_in_hand(P0, thriving(energy(), None))
        .build();
    s.player_mut(P0).set_energy(3);
    let s = cast_named(&s, "Thrive", vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCost { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("pay or not: {:?}", s.pending);
    };
    assert_eq!(options.len(), 1);
    assert_eq!(
        queries::choice_labels(&s).first().map(String::as_str),
        Some("Pay {E}{E}")
    );
    let paid = option(&s, P0, 0);
    assert_eq!((paid.player(P0).energy(), paid.player(P0).life), (1, 25));
    let declined = option(&s, P0, 1);
    assert_eq!(
        (declined.player(P0).energy(), declined.player(P0).life),
        (3, 20)
    );

    let mut s = Scenario::new()
        .card_in_hand(
            P0,
            thriving(
                energy(),
                Some(Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                }),
            ),
        )
        .build();
    s.player_mut(P0).set_energy(1);
    let s = cast_named(&s, "Thrive", vec![]);
    assert!(s.pending.is_none(), "can't pay with one: {:?}", s.pending);
    assert_eq!((s.player(P0).energy(), s.player(P0).life), (1, 19));
}

/// Rules 107.14 / 118.12: "you may pay any amount of {E}. [It] deals that
/// much damage": the payer picks how many of their counters to pay, and
/// that many is X.
#[test]
fn rule_107_14_paying_any_amount_of_energy() {
    let bolt = sorcery(
        "Discharge",
        vec![TargetSpec::creature()],
        Effect::Sequence(vec![
            Effect::energy(PlayerRef::Controller, 3),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                })),
                otherwise: None,
            },
        ]),
    );
    let mut s = Scenario::new()
        .card_in_hand(P0, bolt)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    s.player_mut(P0).set_energy(1);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_named(&s, "Discharge", vec![Target::Object(angel)]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCost { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("how much: {:?}", s.pending);
    };
    assert_eq!(options.len(), 4, "one to four");
    let three = option(&s, P0, 2);
    assert_eq!(three.player(P0).energy(), 1);
    assert_eq!(three.object(angel).unwrap().damage, 3);
    let all = option(&s, P0, 3);
    assert_eq!(all.player(P0).energy(), 0);
    assert!(all.object(angel).is_none(), "four damage kills the 4/4");
    let none = option(&s, P0, 4);
    assert_eq!(none.player(P0).energy(), 4);
    assert_eq!(none.object(angel).unwrap().damage, 0);
}

/// Rules 107.14 / 118.3: "Pay {E}{E}. If you can't, ...": with two, they're
/// paid (no choice); with one, nothing is paid and the other branch
/// happens.
#[test]
fn rule_107_14_paying_energy_if_you_can() {
    let must = sorcery(
        "Must",
        vec![],
        Effect::if_else(
            Condition::AmountAtLeast {
                amount: Amount::energy(PlayerRef::Controller),
                n: 2,
            },
            Effect::pay_energy(PlayerRef::Controller, 2),
            Effect::Sequence(vec![
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(2),
                },
                Effect::energy(PlayerRef::Controller, 1),
            ]),
        ),
    );
    let mut s = Scenario::new().card_in_hand(P0, must.clone()).build();
    s.player_mut(P0).set_energy(2);
    let paid = cast_named(&s, "Must", vec![]);
    assert_eq!((paid.player(P0).energy(), paid.player(P0).life), (0, 20));
    s.player_mut(P0).set_energy(1);
    let short = cast_named(&s, "Must", vec![]);
    assert_eq!((short.player(P0).energy(), short.player(P0).life), (2, 18));
}

/// Rules 122.6 / 603.2c / 107.14: "whenever you get one or more {E}"
/// triggers once for each instruction, however many it gives, and only for
/// the player who gets them.
#[test]
fn rule_122_6_whenever_you_get_energy() {
    let gorger = energy_card(
        "Gorger",
        Ability::triggered(
            Trigger::gets_counters(Who::You, CounterKind::energy()),
            vec![],
            Effect::gain_life(1),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, gorger)
        .card_in_hand(
            P0,
            sorcery("Charge", vec![], Effect::energy(PlayerRef::Controller, 3)),
        )
        .card_in_hand(
            P0,
            sorcery("Gift", vec![], Effect::energy(PlayerRef::EachOpponent, 3)),
        )
        .build();
    let s1 = cast_named(&s, "Charge", vec![]);
    assert_eq!(s1.stack.len(), 1, "one trigger for three energy");
    let s1 = resolve_top(&s1);
    assert_eq!(s1.player(P0).life, 21);
    let s2 = cast_named(&s, "Gift", vec![]);
    assert_eq!(s2.player(P1).energy(), 3);
    assert!(s2.stack.is_empty(), "the opponent got them");
}

/// Rules 701.34a / 122.6: proliferate offers a player with energy and gives
/// them another; "for each kind of counter on target player, give that
/// player another counter of that kind" counts energy and poison.
#[test]
fn rule_701_34a_proliferate_and_another_counter_of_each_kind_count_energy() {
    let spread = sorcery(
        "Spread",
        vec![TargetSpec::player()],
        Effect::AnotherCounterOfEachKind {
            target: 0,
            or_remove: false,
        },
    );
    let mut s = Scenario::new()
        .card_in_hand(P0, spread)
        .card_in_hand(P0, sorcery("Grow", vec![], Effect::Proliferate))
        .build();
    s.player_mut(P0).set_energy(2);
    s.player_mut(P0).set_poison(1);
    let spread = cast_named(&s, "Spread", vec![Target::Player(P0)]);
    assert_eq!(
        (spread.player(P0).energy(), spread.player(P0).poison()),
        (3, 2)
    );
    let grow = cast_named(&s, "Grow", vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Proliferate { players, .. },
        ..
    }) = &grow.pending
    else {
        panic!("proliferate: {:?}", grow.pending);
    };
    assert_eq!(players, &vec![P0]);
}

/// Rules 614.1a / 122.6: "if you would put one or more counters on a
/// player, put that many plus one instead" adds one energy too.
#[test]
fn rule_122_6_counters_put_on_players_replacements_apply_to_energy() {
    let constrictor = energy_card(
        "Constrictor",
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put_on_players(None, Who::Any, Who::You),
            instead: Instead::Plus(Amount::Fixed(1)),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, constrictor)
        .card_in_hand(
            P0,
            sorcery("Charge", vec![], Effect::energy(PlayerRef::Controller, 2)),
        )
        .build();
    let s = cast_named(&s, "Charge", vec![]);
    assert_eq!(s.player(P0).energy(), 3);
}

/// Rules 122.1 / 122.6: experience counters are counters a player has:
/// they're counted apart from the other kinds, stay when what gave them is
/// gone, and proliferate adds one.
#[test]
fn rule_122_1_experience_counters() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            sorcery(
                "Learn",
                vec![],
                Effect::experience(PlayerRef::Controller, 2),
            ),
        )
        .card_in_hand(
            P0,
            sorcery(
                "Profit",
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::experience(PlayerRef::Controller),
                },
            ),
        )
        .card_in_hand(P0, sorcery("Grow", vec![], Effect::Proliferate))
        .build();
    let mut s = cast_named(&s, "Learn", vec![]);
    s.player_mut(P0).set_energy(5);
    assert_eq!(s.player(P0).counter(&CounterKind::experience()), 2);
    assert_eq!(s.player(P1).counter(&CounterKind::experience()), 0);
    let labels: Vec<_> = queries::turn_view(&s)
        .player_counters
        .into_iter()
        .map(|c| (c.label, c.count))
        .collect();
    assert!(
        labels.contains(&("experience".to_string(), 2)),
        "{labels:?}"
    );
    let grown = cast_named(&s, "Grow", vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Proliferate { players, .. },
        ..
    }) = &grown.pending
    else {
        panic!("proliferate: {:?}", grown.pending);
    };
    assert_eq!(players, &vec![P0]);
    let s = cast_named(&s, "Profit", vec![]);
    assert_eq!(
        s.player(P0).life,
        22,
        "two experience counters, not the energy"
    );
}

/// Rules 107.3a / 107.14 / 602.2b: "Pay X {E}: ..." announces X, no more
/// than the energy there is, and the effect reads it; "the energy you've
/// paid or lost this turn" counts every counter that left you.
#[test]
fn rule_107_14_paying_x_energy_and_the_energy_lost_this_turn() {
    let sphinx = energy_card(
        "Sphinx",
        Ability::activated(
            vec![Cost::PayEnergyAmount(Amount::X)],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        )
        .with_text("Pay X {E}: You gain X life."),
    );
    let lost = sorcery(
        "Tally",
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::SumEvents {
                event: EventFilter::new(EventKind::CountersRemoved)
                    .with(EventPredicate::CountersOnPlayer(Who::You))
                    .with(EventPredicate::Counter(CounterKind::energy())),
                window: Window::ThisTurn,
            },
        },
    );
    let mut s = Scenario::new()
        .permanent(P0, sphinx)
        .card_in_hand(P0, lost)
        .build();
    s.player_mut(P0).set_energy(5);
    s.player_mut(P1).set_energy(5);
    let sphinx = s.find_on_battlefield_named(P0, "Sphinx").unwrap();
    let pay_x = |s: &GameState, x| activate_x(s, P0, sphinx, 0, vec![], Payment::default(), x);
    assert!(pay_x(&s, 6).is_err(), "only five");
    let s = resolve_top(&pay_x(&s, 3).unwrap());
    assert_eq!((s.player(P0).energy(), s.player(P0).life), (2, 23));
    let s = resolve_top(&pay_x(&s, 0).unwrap());
    let s = resolve_top(&pay_x(&s, 1).unwrap());
    assert_eq!((s.player(P0).energy(), s.player(P0).life), (1, 24));
    let s = cast_named(&s, "Tally", vec![]);
    assert_eq!(s.player(P0).life, 28, "three and one");
}

/// Rules 107.3a / 107.14 / 118.3: "Pay X {E}": X is announced, no more than
/// the energy the player has, beside other energy costs; the target's mana
/// value is that X.
#[test]
fn an_activation_cost_of_x_energy() {
    let plant = CardDefinition::artifact(OracleId::new("test-plant"), "Plant", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::PayEnergyAmount(Amount::X)],
            vec![TargetSpec::object(
                ObjectFilter::creature().mana_value_amount(Amount::X),
            )],
            Effect::exile(Objects::Target(0)),
        ))
        .with_ability(Ability::activated(
            vec![Cost::PayEnergy(2), Cost::PayEnergyAmount(Amount::X)],
            vec![],
            Effect::gain_life(0),
        ));
    let mut s = Scenario::new()
        .permanent(P0, plant)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    s.player_mut(P0).set_energy(3);
    let plant = s.find_on_battlefield_named(P0, "Plant").unwrap();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let use_it =
        |ability, x, targets| activate_x(&s, P0, plant, ability, targets, Payment::default(), x);
    assert!(
        use_it(0, 3, vec![Target::Object(bears)]).is_err(),
        "mana value 2"
    );
    let g = use_it(0, 2, vec![Target::Object(bears)]).unwrap();
    assert_eq!(g.player(P0).energy(), 1);
    assert!(
        resolve_top(&g)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
    let g = use_it(0, 4, vec![Target::Object(giant)]);
    assert!(g.is_err(), "mana value 4");
    assert!(use_it(1, 2, vec![]).is_err(), "two and two");
    assert_eq!(use_it(1, 1, vec![]).unwrap().player(P0).energy(), 0);
    let info = &queries::abilities(&s, plant, None)[0];
    assert!(info.has_x);
    assert!(queries::describe::describe_cost(&Cost::PayEnergyAmount(Amount::X)).contains("X {E}"));
}

/// Rules 122.1 / 107.14: counters leaving a player are an event, whether
/// they pay {E}, an effect has them lose some, or all: "as long as you've
/// paid or lost four or more {E} this turn" adds them up, over this turn
/// only, whoever caused it.
#[test]
fn energy_paid_or_lost_this_turn_adds_up() {
    let energy = CounterKind::energy;
    let vault = energy_card(
        "Vault",
        Ability::activated(vec![Cost::PayEnergy(2)], vec![], Effect::gain_life(1)),
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        condition: Some(Condition::AmountAtLeast {
            amount: Amount::your_counters_lost_this_turn(energy()),
            n: 4,
        }),
        ..ActivatedAbility::new(vec![], vec![], Effect::gain_life(10))
    }));
    let drain = sorcery(
        "Drain",
        vec![],
        Effect::RemovePlayerCounters {
            player: PlayerRef::Controller,
            counter: energy(),
            count: Amount::Fixed(2),
        },
    );
    let clear = sorcery(
        "Clear",
        vec![],
        Effect::LoseAllCounters(PlayerRef::Controller),
    );
    let mut s = Scenario::new()
        .permanent(P0, vault)
        .card_in_hand(P0, drain)
        .card_in_hand(P0, clear)
        .unknown_library(P1, 3)
        .build();
    s.player_mut(P0).set_energy(6);
    let vault = s.find_on_battlefield_named(P0, "Vault").unwrap();
    let ready = |s: &GameState| {
        let ok = activate(s, P0, vault, 1, vec![], Payment::default()).is_ok();
        assert_eq!(ok, queries::can_activate(s, P0, vault, 1));
        ok
    };
    let paid = resolve_top(&activate(&s, P0, vault, 0, vec![], Payment::default()).unwrap());
    assert!(!ready(&paid), "two");
    let lost = cast_named(&paid, "Drain", vec![]);
    assert!(ready(&lost), "two paid and two lost");
    let cleared = cast_named(&paid, "Clear", vec![]);
    assert_eq!(cleared.player(P0).energy(), 0);
    assert!(ready(&cleared), "all of them");
    let next = advance_until(&cleared, |s| {
        s.turn.active_player == P1 && s.priority == Some(P0)
    });
    assert!(!ready(&next), "this turn only");
}

/// Rules 107.3a / 107.14 / 602.2b: "Pay X {E}, ...: ... target creature card
/// with mana value X": X is announced first, the target's mana value is X,
/// and that many energy counters are paid; not without them (118.3).
#[test]
fn rule_107_3a_paying_x_energy_as_an_activation_cost() {
    let nightmare = energy_card(
        "Nightmare",
        Ability::activated_sorcery(
            vec![
                Cost::PayEnergyAmount(Amount::X),
                Cost::SacrificeMatching(ObjectFilter::creature()),
                Cost::ReturnThisToHand,
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        ),
    );
    let mut s = Scenario::new()
        .permanent(P0, nightmare)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .graveyard(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let id = s.find_on_battlefield_named(P0, "Nightmare").unwrap();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let reanimate = |s: &GameState, x: u32, card: ObjectId| {
        activate_x(
            s,
            P0,
            id,
            0,
            vec![Target::Object(card)],
            sacrificing(elves),
            x,
        )
    };
    assert!(!queries::can_activate(&s, P0, id, 0), "no energy");
    s.player_mut(P0).set_energy(4);
    assert!(reanimate(&s, 5, angel).is_err(), "four energy isn't five");
    assert!(reanimate(&s, 4, angel).is_err(), "mana value five isn't X");
    assert!(queries::can_activate(&s, P0, id, 0), "for the Lions");
    let one = resolve_top(&reanimate(&s, 1, lions).unwrap());
    assert_eq!(one.player(P0).energy(), 3);
    assert!(one.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    s.player_mut(P0).set_energy(6);
    let five = reanimate(&s, 5, angel).unwrap();
    assert_eq!(five.player(P0).energy(), 1);
    assert!(five.find_in_hand_named(P0, "Nightmare").is_some());
    let five = resolve_top(&five);
    assert!(five.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Rules 118.9 / 107.14 / 202.3 / 601.2f: "you may cast that card by paying
/// an amount of {E} equal to its mana value rather than paying its mana
/// cost": the mana value of the spell as it's proposed (an Adventure's own,
/// 716.3a; an {X} in its mana cost is 0, 107.3b).
#[test]
fn rule_118_9_casting_for_energy_equal_to_the_mana_value() {
    let raptor = |top: CardDefinition, energy: u32| {
        let that = ObjectFilter::card_in_exile().among(Objects::named("exiled"));
        let mut offer = Effect::may_cast(Objects::Matching(that), false);
        if let Effect::CastIfAble { cost, .. } = &mut offer {
            *cost = Some(effect::OfferedCost::rather_than_mana_cost(vec![
                Cost::PayEnergyAmount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaValue,
                }),
            ]));
        }
        let mut s = Scenario::new()
            .card_in_hand(
                P0,
                sorcery(
                    "Dig",
                    vec![],
                    Effect::Sequence(vec![
                        Effect::ExileFromTopUntil {
                            player: PlayerRef::Controller,
                            until: effect::ExileUntil::Matching(
                                ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                            ),
                            with_source: false,
                        }
                        .named("exiled"),
                        offer,
                    ]),
                ),
            )
            .card_in_library(P0, top)
            .build();
        s.player_mut(P0).set_energy(energy);
        cast_named(&s, "Dig", vec![])
    };
    let by_energy = || Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::default()
    };
    let ogre = |cost: &str| {
        CardDefinition::creature(OracleId::new("test-ogre"), "Ogre", cost, &["Ogre"], 3, 3)
    };
    let offered = |s: &GameState| exiled_owned_by(s, P0)[0];

    // {2}{R}: three energy, no mana.
    let s = raptor(ogre("{2}{R}"), 4);
    let card = offered(&s);
    let pending = queries::pending_cast(&s).unwrap();
    assert_eq!(pending.castable, vec![card]);
    assert_eq!(pending.alternative, Some(AlternativeCost::Offered));
    let words = pending.description.unwrap();
    assert!(words.contains("{E} equal to its mana value"), "{words}");
    let cast = cast_from(&s, P0, card, vec![], by_energy()).unwrap();
    assert_eq!(cast.player(P0).energy(), 1);
    assert!(
        resolve_top(&cast)
            .find_on_battlefield_named(P0, "Ogre")
            .is_some()
    );

    // Two energy isn't three.
    let s = raptor(ogre("{2}{R}"), 2);
    assert!(queries::pending_cast(&s).unwrap().castable.is_empty());
    assert!(cast_from(&s, P0, offered(&s), vec![], by_energy()).is_err());

    // {X}{R}: X is 0, so one.
    let s = raptor(ogre("{X}{R}"), 5);
    let card = offered(&s);
    let cast = cast_from(&s, P0, card, vec![], by_energy()).unwrap();
    assert_eq!(cast.player(P0).energy(), 4);
    let with_x = GameAction::cast(P0, card).x(2).payment(by_energy()).build();
    assert!(apply(&s, with_x, &ApplyFlags::NONE).is_err());

    // Cast as its Adventure, the Adventure's mana value: one, not three.
    let bolt = CardDefinition::instant(OracleId::new("test-ogre-side"), "Side", "{R}")
        .spell(vec![], Effect::gain_life(1));
    let s = raptor(ogre("{2}{R}").with_adventure(bolt), 5);
    let card = offered(&s);
    let cast = act(
        &s,
        GameAction::cast(P0, card)
            .adventure(true)
            .payment(by_energy())
            .build(),
    );
    assert_eq!(cast.player(P0).energy(), 4);
}
