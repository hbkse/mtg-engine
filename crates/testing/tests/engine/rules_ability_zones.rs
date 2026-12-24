//! Where abilities function (rule 113.6): an ability granted to a card in
//! exile that states it functions there (113.6b: "if this card is
//! exiled") works from exile, triggered or activated.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Exile target card from your graveyard. It gains [ability]."
fn exile_and_grant(ability: Ability) -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-exile-and-grant"),
        "Test Exile and Grant",
        "{0}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::Continuous {
                what: Objects::named("exiled"),
                kind: ContinuousEffectKind::GainAbility(Box::new(ability)),
                until_end_of_turn: false,
            },
        ]),
    )
}

fn exiled(s: &GameState, card: &OracleId) -> ObjectId {
    *s.exile
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .expect("exiled")
}

/// Casts the granting sorcery on P0's Grizzly Bears card in the graveyard
/// and resolves it.
fn granted(ability: Ability, scenario: Scenario) -> GameState {
    let s = scenario
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, exile_and_grant(ability))
        .build();
    let sorcery = s.find_in_hand_named(P0, "Test Exile and Grant").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    resolve_top(
        &cast_from(
            &s,
            P0,
            sorcery,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    )
}

/// Rules 113.6 / 113.6b: a triggered ability an effect grants to a card in
/// exile, stating it functions there, triggers from exile.
#[test]
fn rule_113_6b_a_triggered_ability_granted_in_exile_functions_there() {
    let s = granted(
        Ability::triggered_in_exile(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            None,
            vec![],
            Effect::gain_life(2),
        ),
        Scenario::new().hand(P0, &[FOREST]),
    );
    exiled(&s, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 1, "the exiled card's ability triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 113.6 / 113.6b: an activated ability an effect grants to a card in
/// exile, stating it functions there, is activated from exile by the card's
/// owner, not by another player.
#[test]
fn rule_113_6b_an_activated_ability_granted_in_exile_functions_there() {
    let s = granted(
        Ability::Activated(ActivatedAbility::new(vec![], vec![], Effect::gain_life(3)).in_exile()),
        Scenario::new(),
    );
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let index = s
        .abilities_of(bears)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("granted");
    assert!(queries::can_activate(&s, P0, bears, index));
    assert!(activate(&s, P1, bears, index, vec![], Payment::default()).is_err());
    let s = activate(&s, P0, bears, index, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 113.6: an ability that doesn't say it functions in exile doesn't:
/// a granted battlefield ability of an exiled card can't be activated.
#[test]
fn rule_113_6_a_battlefield_ability_granted_in_exile_doesnt_function() {
    let s = granted(
        Ability::Activated(ActivatedAbility::new(vec![], vec![], Effect::gain_life(3))),
        Scenario::new(),
    );
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let index = s
        .abilities_of(bears)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("granted");
    assert!(activate(&s, P0, bears, index, vec![], Payment::default()).is_err());
}

/// "As long as this card is in your graveyard and you control a Plains,
/// creatures you control have first strike" (Valor).
fn test_valor() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-valor"),
        "Test Valor",
        "{0}",
        &["Incarnation"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::this_card_in_your_graveyard(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .subtype("Plains")
                            .you_control(),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            },
        ]),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}

/// Rules 113.6b / 604.2 / 613.1f: a static ability that says it works in
/// its owner's graveyard ("as long as this card is in your graveyard")
/// applies in the layer system from there, and only from there: not while
/// the card is on the battlefield, and not without its other condition.
#[test]
fn rule_113_6b_a_static_ability_works_from_the_graveyard_in_the_layers() {
    let sc = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
            .battlefield(P1, &[GRIZZLY_BEARS])
    };
    let s = sc().card_in_graveyard(P0, test_valor()).build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let has = |s: &GameState, id| s.has_keyword(id, Keyword::FirstStrike);
    assert!(has(&s, mine), "from the graveyard");
    assert!(!has(&s, theirs), "creatures you control");
    // On the battlefield, the condition doesn't hold.
    let s = sc().permanent(P0, test_valor()).build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!has(&s, mine));
    // In the graveyard without a Plains.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_graveyard(P0, test_valor())
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!has(&s, mine));
}

/// A legendary Bear with an eminence cost reduction, an eminence trigger, an
/// ability with nothing said about zones and one that works only in the
/// command zone, castable from there.
fn test_eminence() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-eminence"),
        "Test Eminence",
        "{2}",
        &["Bear"],
        2,
        2,
    )
    // "As long as this is in the command zone or on the battlefield, other
    // Bear spells you cast cost {1} less to cast."
    .with_ability(Ability::as_long_as(
        Condition::this_in_command_zone_or_on_battlefield(),
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Bear").other(),
            amount: 1,
            per: None,
        },
    ))
    // "Whenever you cast another Bear spell, if this is in the command zone
    // or on the battlefield, you gain 1 life."
    .with_ability(Ability::eminence(
        Trigger::On(mtg_engine::event::EventFilter::cast(
            Who::You,
            ObjectFilter::spell().subtype("Bear").other(),
        )),
        vec![],
        Effect::gain_life(1),
    ))
    // "Creatures you control have flying": on the battlefield only.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control(),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
    // "Whenever you cast a spell, you gain 10 life": likewise.
    .with_ability(Ability::triggered(
        Trigger::On(mtg_engine::event::EventFilter::cast(
            Who::You,
            ObjectFilter::spell(),
        )),
        vec![],
        Effect::gain_life(10),
    ))
    // "{0}: You gain 100 life": likewise.
    .with_ability(Ability::Activated(ActivatedAbility::new(
        vec![],
        vec![],
        Effect::gain_life(100),
    )))
    // "Put this onto the battlefield from the command zone."
    .with_ability(Ability::Activated(
        ActivatedAbility::new(vec![], vec![], Effect::put_onto_battlefield(Objects::This))
            .in_command_zone(),
    ))
    .with_ability(Ability::may_cast_this_from(FilterZone::Command))
}

/// Rules 113.6 / 113.6b: a card in the command zone has only the abilities
/// that say they function there, its owner's; on the battlefield, those that
/// name both zones work with the rest.
#[test]
fn rule_113_6b_abilities_that_function_in_the_command_zone_or_on_the_battlefield() {
    let s = Scenario::new()
        .card_in_command_zone(P0, test_eminence())
        .battlefield(P0, &[FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    // {1}{G} costs {1} less, and only the eminence trigger is there.
    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&[forest])).unwrap();
    assert_eq!(s.stack.len(), 2, "one trigger above the spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));

    // On the battlefield, they work with the others.
    let s = Scenario::new()
        .permanent(P0, test_eminence())
        .battlefield(P0, &[FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&[forest])).unwrap();
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P0).life, 31);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Rule 113.6b: the opponent's eminence does nothing for you, and in a
/// graveyard or a hand it does nothing at all.
#[test]
fn rule_113_6b_eminence_is_the_owners_and_only_from_those_two_zones() {
    for sc in [
        Scenario::new().card_in_command_zone(P1, test_eminence()),
        Scenario::new().card_in_graveyard(P0, test_eminence()),
        Scenario::new().card_in_hand(P0, test_eminence()),
        Scenario::new().card_in_exile(P0, test_eminence()),
    ] {
        let s = sc
            .battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let forests = s.battlefield.clone();
        assert!(cast_from(&s, P0, bears, vec![], Payment::tap(&forests[..1])).is_err());
        let s = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap();
        assert_eq!(s.stack.len(), 1);
    }
}

/// Rules 113.6b / 602.2: an activated ability that works in the command zone
/// is its owner's to activate there; one that doesn't say so isn't activated
/// there, nor the other way round on the battlefield.
#[test]
fn rule_113_6b_an_activated_ability_from_the_command_zone() {
    let s = Scenario::new()
        .card_in_command_zone(P0, test_eminence())
        .build();
    let card = s.command[0];
    let index = |s: &GameState, id, from_command| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.from_command == from_command))
            .unwrap()
    };
    let (here, there) = (index(&s, card, true), index(&s, card, false));
    assert!(queries::can_activate(&s, P0, card, here));
    assert!(activate(&s, P0, card, there, vec![], Payment::default()).is_err());
    assert!(activate(&s, P1, card, here, vec![], Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, card, here, vec![], Payment::default()).unwrap());
    // Rule 400.7: it left the command zone for the battlefield.
    assert!(s.command.is_empty());
    let card = s.battlefield[0];
    assert!(activate(&s, P0, card, here, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, card, there, vec![], Payment::default()).is_ok());
}

/// Rules 603.4 / 113.7a: the "if" of an eminence ability is checked again as
/// it resolves: with its source in neither zone, it does nothing.
#[test]
fn rule_603_4_eminence_checks_its_zones_again_as_it_resolves() {
    let s = Scenario::new()
        .permanent(P0, test_eminence())
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let source = s
        .permanents()
        .find(|o| o.card.name == "Test Eminence")
        .unwrap()
        .id;
    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&[forest])).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let mut s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Object(source)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    // Two "whenever you cast a spell" (Bears, Bolt), the Bolt, and eminence.
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 40, "eminence gained nothing");
}

/// Rules 601.2a / 408: a spell cast from the command zone was cast from
/// there, and `Window::ThisGame` remembers each time for the whole game
/// ("for each time you've cast [it] from the command zone this game", 903.8).
#[test]
fn rule_903_8_the_spells_cast_from_the_command_zone_this_game() {
    let count = |s: &GameState, amount: &Amount| s.evaluate_amount(amount, P0, None);
    let from_command = Amount::CountEvents {
        event: mtg_engine::event::EventFilter::cast(Who::You, ObjectFilter::spell().you_own())
            .from(FilterZone::Command),
        window: mtg_engine::event::Window::ThisGame,
    };
    let s = Scenario::new()
        .card_in_command_zone(P0, test_eminence())
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.command[0];
    let lands = s.battlefield.clone();
    assert_eq!(count(&s, &from_command), 0);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&lands[..2])).unwrap();
    assert!(s.command.is_empty());
    assert_eq!(count(&s, &from_command), 1);
    let s = resolve_top(&s);
    // From the hand doesn't count.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = cast_from(&s, P0, bears, vec![], Payment::tap(&lands[2..])).unwrap();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    for turn in 2..=5 {
        s = advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        });
    }
    assert_eq!(count(&s, &from_command), 1, "turns later");
    // Rule 903.3: with no commander in the game, none was cast.
    assert_eq!(count(&s, &Amount::times_commander_cast()), 0);
}

/// Rules 106.6 / 400.7a / 614.1c: "if you spend this mana to cast [it], it
/// enters with a number of additional +1/+1 counters on it equal to the
/// number of times it's been cast from the command zone this game": this
/// time included, and every time before, but no other card's, nor a casting
/// from elsewhere.
#[test]
fn the_times_this_card_was_cast_from_the_command_zone() {
    let general = |name: &str| {
        CardDefinition::creature(OracleId::new(name), name, "{G}", &[], 1, 1)
            .with_ability(Ability::may_cast_this_from(FilterZone::Command))
    };
    let palace = CardDefinition::land(OracleId::new("test-palace"), "Palace").with_ability(
        Ability::mana_ability(
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Green]),
                restriction: None,
                rider: Some(mtg_engine::mana::ManaRider::SpellGainsAbility {
                    spells: ObjectFilter::spell().with_type(CardType::Creature),
                    ability: Box::new(Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::CountEvents {
                            event: mtg_engine::event::EventFilter::cast(
                                Who::You,
                                ObjectFilter::spell().you_own().same_card_as(Objects::This),
                            )
                            .from(FilterZone::Command),
                            window: mtg_engine::event::Window::ThisGame,
                        },
                        condition: None,
                    })),
                }),
                persistent: false,
            },
        ),
    );
    let retreat = CardDefinition::sorcery(OracleId::new("test-retreat"), "Retreat", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoCommandZone(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, palace)
        .card_in_command_zone(P0, general("Ana"))
        .card_in_command_zone(P0, general("Bruse"))
        .card_in_hand(P0, general("Cho"))
        .card_in_hand(P0, retreat.clone())
        .card_in_hand(P0, retreat)
        .build();
    let palace = s.find_on_battlefield_named(P0, "Palace").unwrap();
    let play = |s: &GameState, name: &str| {
        let card = s
            .objects
            .values()
            .find(|o| o.card.name == name && !o.is_on_battlefield())
            .unwrap()
            .id;
        let s = activate(s, P0, palace, 0, vec![], Payment::default()).unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        let there = s.find_on_battlefield_named(P0, name).unwrap();
        let n = s
            .object(there)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne);
        (s, there, n)
    };
    let back = |s: &GameState, it: ObjectId| {
        let card = s.find_in_hand_named(P0, "Retreat").unwrap();
        let targets = vec![Target::Object(it)];
        resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
    };
    let (s, ana, n) = play(&s, "Ana");
    assert_eq!(n, 1);
    let (s, _, n) = play(&back(&s, ana), "Ana");
    assert_eq!(n, 2);
    let (s, _, n) = play(&s, "Bruse");
    assert_eq!(n, 1, "not the other card's");
    let (_, _, n) = play(&s, "Cho");
    assert_eq!(n, 0, "cast from the hand");
}

/// Rules 106.6 / 603.7a: "when you spend this mana to cast [a spell], gain
/// life equal to the number of times it's been cast from the command zone
/// this game": the card that spell is, the casting that spent it included.
#[test]
fn the_times_the_spell_mana_was_spent_on_was_cast_from_the_command_zone() {
    let general = |name: &str| {
        CardDefinition::creature(OracleId::new(name), name, "{G}", &[], 1, 1)
            .with_ability(Ability::may_cast_this_from(FilterZone::Command))
    };
    let hall = CardDefinition::land(OracleId::new("test-hall"), "Hall").with_ability(
        Ability::mana_ability(
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Green]),
                restriction: None,
                rider: Some(mtg_engine::mana::ManaRider::WhenSpent {
                    spells: ObjectFilter::spell().with_type(CardType::Creature),
                    effect: Box::new(Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::CountEvents {
                            event: mtg_engine::event::EventFilter::cast(
                                Who::You,
                                ObjectFilter::spell()
                                    .you_own()
                                    .same_card_as(Objects::Triggering),
                            )
                            .from(FilterZone::Command),
                            window: mtg_engine::event::Window::ThisGame,
                        },
                    }),
                    on_ability: None,
                    this_turn: false,
                }),
                persistent: false,
            },
        ),
    );
    let retreat = CardDefinition::sorcery(OracleId::new("test-retreat"), "Retreat", "{0}").spell(
        vec![],
        Effect::PutIntoCommandZone(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .permanent(P0, hall)
        .card_in_command_zone(P0, general("Ana"))
        .card_in_command_zone(P0, general("Bruse"))
        .card_in_hand(P0, general("Cho"))
        .card_in_hand(P0, retreat)
        .build();
    let hall = s.find_on_battlefield_named(P0, "Hall").unwrap();
    // The life gained from casting `name`.
    let play = |s: &GameState, name: &str| {
        let card = s
            .objects
            .values()
            .find(|o| o.card.name == name && !o.is_on_battlefield())
            .unwrap()
            .id;
        let before = s.player(P0).life;
        let s = activate(s, P0, hall, 0, vec![], Payment::default()).unwrap();
        let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
        // The trigger, then the spell.
        let s = resolve_top(&resolve_top(&s));
        let gained = s.player(P0).life - before;
        (s, gained)
    };
    let (s, n) = play(&s, "Ana");
    assert_eq!(n, 1);
    let card = s.find_in_hand_named(P0, "Retreat").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let (s, n) = play(&s, "Ana");
    assert_eq!(n, 2);
    let (s, n) = play(&s, "Bruse");
    assert_eq!(n, 1, "not the other card's");
    let (_, n) = play(&s, "Cho");
    assert_eq!(n, 0, "cast from the hand");
}

/// Rules 503.1 / 614.10: "at the beginning of your first upkeep" is the
/// first one that begins, however many turns were before it.
#[test]
fn your_first_upkeep_may_come_after_a_skipped_one() {
    let serpent =
        CardDefinition::creature(OracleId::new("test-serpent"), "Serpent", "{0}", &[], 1, 1)
            .with_ability(
                Ability::at_your_first_upkeep_in_command_zone(Effect::gain_life(1))
                    .with_text("At the beginning of your first upkeep, gain 1 life."),
            );
    let hub = CardDefinition::enchantment(OracleId::new("test-hub"), "Hub", "{0}").with_ability(
        Ability::Static(StaticAbility::SkipStep {
            who: Who::Any,
            step: Step::Upkeep,
        }),
    );
    let destroy = CardDefinition::instant(OracleId::new("test-destroy"), "Destroy", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    // P0's life in the main phase of each of their first three turns; the
    // Hub, if there's one, is gone after the first.
    let life_each_turn = |skipping: bool| {
        let mut s = Scenario::new()
            .active_player(P1)
            .card_in_command_zone(P0, serpent.clone())
            .card_in_hand(P0, destroy.clone())
            .unknown_library(P0, 20)
            .unknown_library(P1, 20);
        if skipping {
            s = s.permanent(P1, hub.clone());
        }
        let mut s = s.build();
        let mut lives = vec![];
        for _ in 0..3 {
            s = advance_until(&s, |s| {
                s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
            });
            lives.push(s.player(P0).life);
            if let Some(hub) = s.find_on_battlefield_named(P1, "Hub") {
                let card = s.find_in_hand_named(P0, "Destroy").unwrap();
                let targets = vec![Target::Object(hub)];
                s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
            }
            s = advance_until(&s, |s| s.turn.active_player == P1);
        }
        lives
    };
    assert_eq!(life_each_turn(false), [21, 21, 21]);
    assert_eq!(life_each_turn(true), [20, 21, 21]);
}

/// Rule 700.1: "for each time they've cast [a spell] this game", they being
/// the target player.
#[test]
fn the_times_the_target_player_has_cast_a_spell() {
    let insight = CardDefinition::instant(OracleId::new("test-insight"), "Insight", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::CountEvents {
                event: mtg_engine::event::EventFilter::cast(
                    Who::Any,
                    ObjectFilter::spell().with_type(CardType::Artifact),
                )
                .with(mtg_engine::event::EventPredicate::PlayerIs(
                    PlayerRef::Target(0),
                ))
                .from(FilterZone::Hand),
                window: mtg_engine::event::Window::ThisGame,
            },
        },
    );
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{0}");
    let s = Scenario::new()
        .card_in_hand(P0, relic.clone())
        .card_in_hand(P0, relic)
        .card_in_hand(P0, insight)
        .build();
    let play = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
    };
    let s = play(&play(&s, "Relic", vec![]), "Relic", vec![]);
    let life = |p| play(&s, "Insight", vec![Target::Player(p)]).player(p).life;
    assert_eq!((life(P0), life(P1)), (22, 20));
}

/// Rule 408.1: a card in the command zone is public, and isn't an emblem;
/// a filter can name the zone.
#[test]
fn a_card_in_the_command_zone_is_a_public_card_there() {
    let s = Scenario::new()
        .card_in_command_zone(P0, test_eminence())
        .build();
    let card = s.command[0];
    assert!(s.visible_to(card, P1));
    let count = |f: ObjectFilter| {
        let amount = Amount::Aggregate {
            over: Objects::Matching(f),
            what: Aggregate::Count,
        };
        s.evaluate_amount(&amount, P0, None)
    };
    assert_eq!(count(ObjectFilter::in_zone(FilterZone::Command)), 1);
    assert_eq!(count(ObjectFilter::in_zone(FilterZone::Any)), 1);
    assert_eq!(count(ObjectFilter::in_zone(FilterZone::Exile)), 0);
    assert_eq!(
        count(ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Emblem)),
        0
    );
    assert!(queries::effects_view(&s, None).is_empty());
}

/// Rules 113.6b / 113.6k: "return this card from your graveyard or from
/// exile": one ability its owner activates in either zone, and in no other.
#[test]
fn rule_113_6k_an_ability_that_works_in_the_graveyard_and_in_exile() {
    let immortal = CardDefinition::creature(
        OracleId::new("test-immortal"),
        "Test Immortal",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            from_exile: true,
            ..ActivatedAbility::new(vec![], vec![], Effect::ReturnToHand(Objects::This))
        })
        .with_text("{0}: Return this card from your graveyard or from exile to your hand."),
    );
    let returns = |s: &GameState, player: PlayerId, card: ObjectId| {
        activate(s, player, card, 0, vec![], Payment::default()).map(|s| resolve_top(&s))
    };
    for scenario in [
        Scenario::new().card_in_graveyard(P0, immortal.clone()),
        Scenario::new().card_in_exile(P0, immortal.clone()),
    ] {
        let s = scenario.build();
        let card = s
            .find_in_graveyard_named(P0, "Test Immortal")
            .or_else(|| exiled_owned_by(&s, P0).first().copied())
            .unwrap();
        let after = returns(&s, P0, card).unwrap();
        assert!(after.find_in_hand_named(P0, "Test Immortal").is_some());
        let theirs = act(&s, GameAction::pass(P0));
        assert!(returns(&theirs, P1, card).is_err(), "only its owner");
    }
    let s = Scenario::new().permanent(P0, immortal.clone()).build();
    let id = s.find_on_battlefield_named(P0, "Test Immortal").unwrap();
    assert!(returns(&s, P0, id).is_err(), "not on the battlefield");
    let s = Scenario::new().card_in_hand(P0, immortal).build();
    assert!(
        returns(&s, P0, s.player(P0).hand[0]).is_err(),
        "nor in hand"
    );
}

/// "As long as Test Brood isn't on the battlefield, it's a 1/1 Insect
/// creature in addition to its other types."
fn brood() -> CardDefinition {
    CardDefinition::planeswalker(OracleId::new("test-brood"), "Test Brood", "{0}", "Brood", 3)
        .with_ability(Ability::while_not_on_the_battlefield(
            CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: vec!["Insect".into()],
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        ))
        .with_ability(Ability::loyalty(-3, vec![], Effect::draw(0)))
}

/// Rule 113.6b: an ability that says what the card is while it isn't on the
/// battlefield works in every other zone, on the stack and outside the
/// game, and not on the battlefield.
#[test]
fn an_ability_that_works_everywhere_but_on_the_battlefield() {
    let is_creature = |s: &GameState, id: ObjectId| {
        let c = s.characteristics(id).unwrap();
        let creature = c.has_type(CardType::Creature);
        assert_eq!(c.has_subtype("Insect"), creature);
        assert!(c.has_type(CardType::Planeswalker) && c.has_subtype("Brood"));
        assert_eq!(c.power, creature.then_some(1));
        creature
    };
    let s = Scenario::new()
        .card_in_hand(P0, brood())
        .card_in_library(P0, brood())
        .card_in_graveyard(P0, brood())
        .card_in_exile(P0, brood())
        .permanent(P0, brood())
        .build();
    let mut seen = 0;
    for o in s.objects.values().filter(|o| o.card.name == "Test Brood") {
        assert_eq!(
            is_creature(&s, o.id),
            o.zone != Zone::Battlefield,
            "{:?}",
            o.zone
        );
        seen += 1;
    }
    assert_eq!(seen, 5);

    // A creature spell, for what counters creature spells.
    let essence = CardDefinition::instant(OracleId::new("test-essence"), "Essence", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Creature),
        )],
        Effect::counter(0),
    );
    // "Creatures enter tapped" (614.12: judged as it would exist on the
    // battlefield).
    let mist = CardDefinition::enchantment(OracleId::new("test-mist"), "Mist", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature(),
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, brood())
        .card_in_hand(P0, essence)
        .permanent(P1, mist)
        .build();
    let card = s.find_in_hand_named(P0, "Test Brood").unwrap();
    let on_stack = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let spell = spell_at(&on_stack, 0);
    let answer = on_stack.find_in_hand_named(P0, "Essence").unwrap();
    let countered = resolve_top(
        &cast_from(
            &on_stack,
            P0,
            answer,
            vec![Target::Object(spell)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(countered.stack.is_empty());
    let entered = resolve_top(&on_stack);
    let walker = entered
        .permanents()
        .find(|o| o.card.name == "Test Brood")
        .unwrap();
    assert!(!walker.tapped, "it enters as no creature");
    assert!(!is_creature(&entered, walker.id));
    // Judged where it is now, not as it last was on the battlefield.
    let gone = act(
        &activate(&entered, P0, walker.id, 1, vec![], Payment::default()).unwrap(),
        GameAction::pass(P0),
    );
    assert!(is_creature(&gone, gone.player(P0).graveyard[0]));
}

/// Rules 400.11c / 613.6: it's a creature card outside the game too; and in
/// a graveyard where cards lose their abilities, since its types come first
/// (layer 4 before layer 6).
#[test]
fn what_a_card_is_off_the_battlefield_outside_the_game_and_without_abilities() {
    let wish = CardDefinition::sorcery(OracleId::new("test-wish"), "Wish", "{0}").spell(
        vec![],
        Effect::from_outside_game_to_hand(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, wish)
        .card_in_sideboard(P0, brood())
        .build();
    let card = s.find_in_hand_named(P0, "Wish").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(
        matches!(
            &s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::FromOutsideGame { candidates, .. },
                ..
            }) if candidates == &[0]
        ),
        "{:?} {:?}",
        s.pending,
        s.stack
    );

    let jailer = CardDefinition::enchantment(OracleId::new("test-jailer"), "Jailer", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::card_in_graveyard(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .card_in_graveyard(P0, brood())
        .permanent(P1, jailer)
        .build();
    let card = s.player(P0).graveyard[0];
    let c = s.characteristics(card).unwrap();
    assert!(c.abilities.is_empty());
    assert!(c.has_type(CardType::Creature) && c.has_subtype("Insect"));
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
}

/// Rules 113.6 / 604.2: "each creature card in your graveyard has encore"
/// works only while the permanent is on the battlefield: in the graveyard
/// it doesn't give itself the ability, nor in the hand for a hand's cards.
#[test]
fn a_grant_to_cards_in_a_zone_works_only_from_the_battlefield() {
    let lord = |zone| {
        CardDefinition::creature(OracleId::new("test-lord"), "Lord", "{2}", &["Pirate"], 2, 2)
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::in_zone(zone)
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::You),
                ability: Box::new(Ability::encore("{3}")),
            }))
    };
    let has = |s: &GameState, id| {
        let abilities = s.abilities_of(id);
        abilities.iter().any(|a| matches!(a, Ability::Encore(_)))
    };
    let s = Scenario::new()
        .card_in_graveyard(P0, lord(FilterZone::Graveyard))
        .build();
    assert!(!has(&s, s.find_in_graveyard_named(P0, "Lord").unwrap()));
    let s = Scenario::new()
        .card_in_hand(P0, lord(FilterZone::Hand))
        .build();
    assert!(!has(&s, s.find_in_hand_named(P0, "Lord").unwrap()));
    // A second one on the battlefield gives it to the one in the graveyard.
    let s = Scenario::new()
        .permanent(P0, lord(FilterZone::Graveyard))
        .card_in_graveyard(P0, lord(FilterZone::Graveyard))
        .build();
    assert!(has(&s, s.find_in_graveyard_named(P0, "Lord").unwrap()));
}

/// Rules 408.1 / 400.7: an effect can put a card from the command zone into
/// its owner's hand.
#[test]
fn a_card_in_the_command_zone_is_put_into_its_owners_hand() {
    let recall = CardDefinition::sorcery(OracleId::new("test-recall"), "Recall", "{0}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::in_zone(
            FilterZone::Command,
        ))),
    );
    let s = Scenario::new()
        .card_in_command_zone(P0, test_eminence())
        .card_in_hand(P0, recall)
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.command.is_empty());
    assert!(s.find_in_hand_named(P0, "Test Eminence").is_some());
}

/// Rule 408.1: permanents put into the command zone
/// (`Effect::PutIntoCommandZone`) are cards there, their abilities no longer
/// functioning (113.6), found by the name given to them; a token ceases to
/// exist (704.5d).
#[test]
fn rule_408_1_permanents_returned_to_the_command_zone() {
    let lord = CardDefinition::creature(OracleId::new("test-lord"), "Lord", "{1}", &[], 1, 1)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().subtype("Bear"),
            1,
            1,
        ));
    let recall = CardDefinition::instant(OracleId::new("test-recall"), "Recall", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PutIntoCommandZone(Objects::Matching(
                ObjectFilter::creature()
                    .not_subtype("Bear")
                    .controlled_by_target(0),
            ))
            .named("returned"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("returned"),
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P1, lord)
        .permanent(
            P1,
            CardDefinition::creature_token("Elf", &[Color::Green], &["Elf"], 1, 1),
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, recall)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let card = s.find_in_hand_named(P0, "Recall").unwrap();
    let recall = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default());
    let s = resolve_top(&recall.unwrap());
    assert_eq!(s.permanents_controlled_by(P1), [bears]);
    assert_eq!(s.power(bears), Some(2));
    let names: Vec<_> = s
        .command
        .iter()
        .map(|id| {
            (
                s.object(*id).unwrap().card.name.to_string(),
                s.object(*id).unwrap().owner,
            )
        })
        .collect();
    assert_eq!(names, [("Lord".to_string(), P1)]);
    assert_eq!(s.player(P0).life, 22);
}
