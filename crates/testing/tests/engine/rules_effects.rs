//! Effects: prevention from a chosen source (rules 609.7-609.7b),
//! characteristics a permanent has as it enters (611.2e), and later text
//! referring back to objects an earlier instruction moved (608.2c).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::*;

/// Rule 205.2a: "the greatest number of [them] that share a card type": an
/// artifact creature shares a type with a creature and with an artifact.
#[test]
fn the_greatest_number_of_cards_sharing_a_card_type() {
    let sharing = |cards: &[OracleId]| {
        let s = Scenario::new().graveyard(P0, cards).build();
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard()),
                what: Aggregate::GreatestNumberSharingACardType,
            },
            P0,
            None,
        )
    };
    assert_eq!(sharing(&[BEAR_CUB, SOL_RING, LIGHTNING_BOLT]), 1);
    assert_eq!(sharing(&[BEAR_CUB, ORNITHOPTER, SOL_RING]), 2);
    assert_eq!(sharing(&[FOREST, ISLAND, PLAINS, BEAR_CUB]), 3);
    assert_eq!(sharing(&[]), 0);
}

/// Rule 205.2a: "cards that share all their card types": exactly the same
/// combination of them; supertypes and subtypes don't count.
#[test]
fn the_greatest_number_of_cards_sharing_all_their_card_types() {
    let sharing = |cards: &[OracleId]| {
        let s = Scenario::new().graveyard(P0, cards).build();
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard()),
                what: Aggregate::GreatestNumberSharingAllCardTypes,
            },
            P0,
            None,
        )
    };
    assert_eq!(sharing(&[BEAR_CUB, ORNITHOPTER]), 1, "one is an artifact");
    assert_eq!(sharing(&[ORNITHOPTER, SOL_RING]), 1, "one is a creature");
    assert_eq!(sharing(&[ORNITHOPTER, BEAR_CUB, ORNITHOPTER]), 2);
    assert_eq!(sharing(&[BEAR_CUB, LLANOWAR_ELVES, SAVANNAH_LIONS]), 3);
    assert_eq!(sharing(&[]), 0);
}

/// Rule 201.2a: "the greatest number of [them] with the same name as one
/// another": the most that have a name in common.
#[test]
fn rule_201_2a_the_greatest_number_sharing_a_name() {
    let sharing = |cards: &[OracleId]| {
        let s = Scenario::new().graveyard(P0, cards).build();
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard()),
                what: Aggregate::GreatestNumberSharingAName,
            },
            P0,
            None,
        )
    };
    assert_eq!(sharing(&[BEAR_CUB, SOL_RING, LIGHTNING_BOLT]), 1);
    assert_eq!(sharing(&[FOREST, SOL_RING, FOREST, FOREST, SOL_RING]), 3);
    assert_eq!(sharing(&[]), 0);
}

/// Rule 107.1 (arithmetic): "if you control a prime number of lands".
#[test]
fn a_condition_on_a_prime_number() {
    let gains = |lands: usize| {
        let spell = CardDefinition::sorcery(OracleId::new("test-prime"), "Test Prime", "{0}")
            .spell(
                vec![],
                Effect::when(
                    Condition::AmountIsPrime(Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        ),
                        what: Aggregate::Count,
                    }),
                    Effect::gain_life(1),
                ),
            );
        let s = Scenario::new()
            .battlefield(P0, &vec![FOREST; lands])
            .card_in_hand(P0, spell)
            .build();
        let card = s.find_in_hand_named(P0, "Test Prime").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        s.player(P0).life == 21
    };
    let primes: Vec<usize> = (0..14).filter(|n| gains(*n)).collect();
    assert_eq!(primes, vec![2, 3, 5, 7, 11, 13]);
}

/// Rules 608.2c / 400.7: "Exile the top card of your library. Then you may
/// sacrifice a creature. If you do, put the exiled card into your hand":
/// the sacrifice moved something else in between, yet "the exiled card"
/// is still the one exiled (`Effect::named`).
#[test]
fn later_text_refers_back_to_the_exiled_card() {
    let spell = CardDefinition::sorcery(OracleId::new("test-refer-back"), "Test Refer", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::call("remembered", Objects::named("exiled")),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().you_control(),
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::named("remembered")))),
                    otherwise: None,
                },
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Refer").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &SERRA_ANGEL).is_none());
    assert_eq!(declined.exile.len(), 1);
    let s = choose(&s, P0, vec![bear]);
    assert!(
        s.find_in_hand(P0, &SERRA_ANGEL).is_some(),
        "the exiled card"
    );
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "not the sacrificed one"
    );
}

/// Rule 608.2c: each name is what its own instruction did, whatever was done
/// between; an instruction that did nothing has none, not what the one
/// before it did; and `Effect::joining` adds to a name.
#[test]
fn a_name_is_what_its_own_instruction_did() {
    let exile_top = |count| {
        Effect::exile(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(count)),
        })
    };
    let gain = |amount| Effect::GainLife {
        player: PlayerRef::Controller,
        amount,
    };
    let after = |effects: Vec<Effect>| {
        let spell = CardDefinition::sorcery(OracleId::new("test-names"), "Test Names", "{0}")
            .spell(vec![], Effect::seq(effects));
        let s = Scenario::new()
            .card_in_hand(P0, spell)
            .library(P0, &[FOREST; 7])
            .build();
        let card = s.find_in_hand_named(P0, "Test Names").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
            .player(P0)
            .life
            - 20
    };
    let two_then_one = || vec![exile_top(2).named("two"), exile_top(1).named("one")];
    let with = |mut first: Vec<Effect>, then: Effect| {
        first.push(then);
        after(first)
    };
    assert_eq!(with(two_then_one(), gain(Amount::named("two"))), 2);
    assert_eq!(with(two_then_one(), gain(Amount::named("one"))), 1);
    let nothing = Effect::Destroy(Objects::Matching(ObjectFilter::creature()));
    assert_eq!(
        after(vec![
            exile_top(2).named("two"),
            nothing.named("destroyed"),
            gain(Amount::named("destroyed")),
        ]),
        0
    );
    assert_eq!(
        after(vec![
            exile_top(2).named("exiled"),
            exile_top(1).joining("exiled"),
            gain(Amount::named("exiled")),
        ]),
        3
    );
}

/// Rule 608.2c: "repeat this process": "this way" is what this pass did, so
/// a pass that doesn't come to an instruction has done nothing by its name.
#[test]
fn a_name_is_what_this_pass_of_a_repeated_process_did() {
    let creature = ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature);
    // "Exile the top card of your library. If it's a creature card, put it
    // onto the battlefield. If you put a card onto the battlefield this
    // way, repeat this process."
    let spell = CardDefinition::sorcery(OracleId::new("test-surge"), "Test Surge", "{0}").spell(
        vec![],
        Effect::RepeatWhile {
            effect: Box::new(Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: creature.clone(),
                    },
                    Effect::put_onto_battlefield(Objects::named("exiled")).named("entered"),
                ),
            ])),
            condition: Condition::Matches {
                what: Objects::named("entered"),
                filter: creature,
            },
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[BEAR_CUB, GRIZZLY_BEARS, FOREST, SERRA_ANGEL])
        .build();
    let card = s.find_in_hand_named(P0, "Test Surge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.battlefield.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1, "it stopped at the Forest");
}

/// A name nothing gives would read as nothing done, so a definition that
/// reads one is found out, in whichever ability it is; so is one that gives
/// a name for nothing.
#[test]
fn a_misused_name_is_found() {
    let card = |given: &'static str| {
        CardDefinition::sorcery(OracleId::new("test-misnamed"), "Test Misnamed", "{0}")
            .with_ability(Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent()),
                vec![],
                Effect::draw(1).named("elsewhere"),
            ))
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::draw(2).named(given),
                    Effect::when(
                        Condition::AmountIsPrime(Amount::named("drawn")),
                        Effect::ReturnToHand(Objects::named("drawn")),
                    ),
                ]),
            )
    };
    assert_eq!(misused_names(&card("drawn")), vec![Name::new("elsewhere")]);
    let mut wrong = misused_names(&card("mistyped"));
    wrong.sort();
    assert_eq!(wrong, ["drawn", "elsewhere", "mistyped"].map(Name::new));
    // "Its controller" reads the name too.
    let its_controllers = CardDefinition::sorcery(OracleId::new("test-its"), "Test Its", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::call("spell", Objects::This),
                Effect::DrawCards {
                    player: PlayerRef::ControllerOf(mtg_engine::effect::That::Called(Name::new(
                        "spell",
                    ))),
                    count: Amount::Fixed(1),
                },
            ]),
        );
    assert_eq!(misused_names(&its_controllers), vec![]);
}

/// Rules 608.2c / 400.7: a tracked card that has since changed zones is a
/// new object and no longer tracked: "reveal the top three cards; put one
/// into your hand, then put the others on the bottom" finds only those
/// still in the library.
#[test]
fn a_tracked_card_that_moved_is_no_longer_tracked() {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(3)),
    };
    let tracked_in_library =
        || ObjectFilter::in_zone(FilterZone::Library).among(Objects::named("remembered"));
    let spell = CardDefinition::sorcery(OracleId::new("test-sift"), "Test Sift", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(top()),
            Effect::call("remembered", top()),
            Effect::choose_objects(PlayerRef::Controller, tracked_in_library(), 1).named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::PutIntoLibrary {
                what: Objects::Matching(tracked_in_library()),
                position: LibraryPosition::Bottom,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[SERRA_ANGEL, ISLAND, FOREST, MOUNTAIN])
        .build();
    let card = s.find_in_hand_named(P0, "Test Sift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let island = s.player(P0).library[1];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names[0], "Mountain", "the others went to the bottom");
    assert_eq!(names.len(), 3);
}

#[test]
fn circle_of_protection_red_prevents_the_next_damage_from_the_chosen_source() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 2)
        .battlefield(P0, &[CIRCLE_OF_PROTECTION_RED])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let bolts = s.player(P1).hand.clone();
    let s = cast_from(
        &s,
        P1,
        bolts[0],
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    // Rule 609.7a: the Bolt on the stack is the only red source; it's
    // chosen as the ability resolves.
    let cop = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_RED)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, cop, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "prevented");
    // The shield is used up: the second Bolt (a different source) hits.
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            bolts[1],
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn rise_from_the_grave_returns_a_black_zombie() {
    // Rule 611.2e: it is a black Zombie as it enters.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[RISE_FROM_THE_GRAVE])
        .build();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISE_FROM_THE_GRAVE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let chars = s.characteristics(lions).unwrap();
    assert!(chars.colors.contains(&Color::Black) && chars.colors.contains(&Color::White));
    assert!(chars.subtypes.contains(&"Zombie".to_string()));
    assert!(chars.subtypes.contains(&"Cat".to_string()));
    assert!(s.entering_with.is_empty());
}

#[test]
fn overmaster_the_next_instant_or_sorcery_cant_be_countered() {
    // Rule 611.2f: it applies to the next such spell as it's cast.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[OVERMASTER, LIGHTNING_BOLT])
        .hand(P1, &[CANCEL])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &OVERMASTER, vec![], Payment::from_pool()));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = match s.stack[0].source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => unreachable!(),
    };
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "Cancel couldn't counter it");
    assert!(s.next_spell_effects.is_empty());
}

#[test]
fn energy_field_prevents_damage_from_a_spell_and_goes_when_a_card_hits_your_graveyard() {
    // Rule 609.7c: Lightning Bolt, a source that isn't a permanent, is
    // prevented from damaging P0.
    let s = Scenario::new()
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[ENERGY_FIELD])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P0, &ENERGY_FIELD).is_some());
    // P0's own Bolt goes to P0's graveyard: Energy Field is sacrificed.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ENERGY_FIELD).is_some());
}

#[test]
fn two_as_though_effects_apply_together() {
    // Rule 609.4a: Vedalken Orrery (cast as though it had flash) and
    // Vizier of the Menagerie (spend mana as though it were any type for
    // creature spells): a Bear Cub on the opponent's turn, paid with red.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[VEDALKEN_ORRERY, VIZIER_OF_THE_MENAGERIE])
        .hand(P0, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

/// Rule 107.1: "you gain life equal to the damage dealt, but not more life
/// than ... the creature's toughness" (Drain Life): the smaller number.
#[test]
fn the_smaller_of_two_amounts() {
    let drain = CardDefinition::sorcery(OracleId::new("test-drain"), "Test Drain", "{X}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Min(vec![
                    Amount::X,
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                ]),
            },
        ]),
    );
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Colorless, 5)
            .card_in_hand(P0, drain.clone())
            .battlefield(P1, &[BEAR_CUB])
            .build()
    };
    let drained = |x: u32| {
        let s = position();
        let card = s.find_in_hand_named(P0, "Test Drain").unwrap();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        resolve_top(&act(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bear)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
        ))
        .player(P0)
        .life
    };
    assert_eq!(drained(5), 22, "no more than its toughness");
    assert_eq!(drained(1), 21, "no more than X");
}

/// Rules 701.9b / 107.3: "target player discards X cards at random" (Mind
/// Twist): the number is computed as it resolves, and no one chooses.
#[test]
fn discard_x_cards_at_random() {
    let twist = CardDefinition::sorcery(OracleId::new("test-twist"), "Test Twist", "{X}").spell(
        vec![TargetSpec::player()],
        Effect::DiscardAtRandom {
            player: PlayerRef::Target(0),
            count: Amount::X,
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .card_in_hand(P0, twist)
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Twist").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Rule 202.1: "for each different mana cost among nonland cards in your
/// graveyard" (Embodiment of Agonies): {1}{G} and {G}{1} are one cost,
/// {1}{G} and {G}{G} two, and a land has none.
#[test]
fn different_mana_costs() {
    let card = |name: &str, cost: &str| {
        CardDefinition::sorcery(OracleId::new(name), name, cost).spell(vec![], Effect::draw(1))
    };
    let s = Scenario::new()
        .card_in_graveyard(P0, card("a", "{1}{G}"))
        .card_in_graveyard(P0, card("b", "{1}{G}"))
        .card_in_graveyard(P0, card("c", "{G}{G}"))
        .card_in_graveyard(P0, card("d", "{2}"))
        .graveyard(P0, &[FOREST])
        .build();
    let amount = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
        what: Aggregate::DistinctManaCosts,
    };
    assert_eq!(s.evaluate_amount(&amount, P0, None), 3);
}

/// Rule 404.2: "if this card is in your graveyard with three or more
/// creature cards above it" (Nether Shadow): the cards put there after it.
#[test]
fn cards_above_it_in_a_graveyard() {
    let shadow = CardDefinition::creature(OracleId::new("test-shadow"), "Shadow", "{0}", &[], 1, 1);
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB])
        .card_in_graveyard(P0, shadow)
        .graveyard(P0, &[SAVANNAH_LIONS, FOREST, BEAR_CUB])
        .build();
    let shadow = *s
        .player(P0)
        .graveyard
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Shadow")
        .unwrap();
    let above = Amount::Quantity {
        of: Objects::This,
        what: Quantity::CardsAboveIt(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        ),
    };
    assert_eq!(s.evaluate_amount(&above, P0, Some(shadow)), 2);
}

/// Rule 111.4: "create a black Spirit creature token. Its power is equal to
/// that creature's power and its toughness is equal to that creature's
/// toughness" (Broken Visage): two numbers, each as computed.
#[test]
fn a_token_with_power_and_toughness_computed_separately() {
    let spirit = CardDefinition::creature(
        OracleId::new("test-spirit"),
        "Spirit",
        "",
        &["Spirit"],
        0,
        0,
    );
    let visage = CardDefinition::instant(OracleId::new("test-visage"), "Test Visage", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::sized_tokens_pt(
                spirit,
                Amount::Fixed(1),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, visage)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Visage").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let token = s.find_on_battlefield_named(P0, "Spirit").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(2), Some(1)));
}

/// Rule 122.6: "creatures your opponents control can't have +1/+1 counters
/// put on them" (Blightbeetle): other kinds still can.
#[test]
fn cant_have_counters_of_one_kind_put_on_them() {
    let beetle = CardDefinition::creature(OracleId::new("test-beetle"), "Beetle", "{0}", &[], 1, 1)
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::creature().opponent_controls(),
            Some(CounterKind::PlusOnePlusOne),
        )));
    let grow = |kind: CounterKind| {
        CardDefinition::instant(OracleId::new("test-grow"), "Test Grow", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: kind,
                count: Amount::Fixed(1),
            },
        )
    };
    let counters = |kind: CounterKind| {
        let s = Scenario::new()
            .permanent(P0, beetle.clone())
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P1, grow(kind.clone()))
            .active_player(P1)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(P1, "Test Grow").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P1,
                card,
                vec![Target::Object(bear)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        s.object(bear).unwrap().counter(&kind)
    };
    assert_eq!(counters(CounterKind::PlusOnePlusOne), 0);
    assert_eq!(counters(CounterKind::MinusOneMinusOne), 1);
}

fn this_way(kind: EventKind) -> EventFilter {
    EventFilter::new(kind).with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
}

fn count_this_way(event: EventFilter) -> Amount {
    Amount::CountEvents {
        event,
        window: Window::ThisResolution,
    }
}

/// Rules 608.2c / 608.2h: "each player may discard up to three cards. Mind
/// Bomb deals damage to each player equal to 3 minus the number of cards
/// they discarded this way": every discard first, then each player's own
/// count (a discard earlier in the turn doesn't count).
#[test]
fn each_players_own_result_this_way() {
    let bomb = CardDefinition::sorcery(OracleId::new("test-bomb"), "Test Bomb", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DiscardAnyNumber {
                    player: PlayerRef::ThatPlayer,
                    max: Some(Amount::Fixed(3)),
                }),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ThatPlayer),
                    amount: Amount::Minus(
                        Box::new(Amount::Fixed(3)),
                        Box::new(count_this_way(this_way(EventKind::Discarded))),
                    ),
                }),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, bomb)
        .hand(P0, &[FOREST, ISLAND])
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Bomb").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let mine = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![mine]);
    let theirs = s.player(P1).hand.clone();
    let s = choose(&s, P1, theirs);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 608.2h: "each player discards their hand, then draws cards equal to
/// the greatest number of cards a player discarded this way" (Jace's
/// Archivist).
#[test]
fn the_greatest_number_a_player_did_this_way() {
    let archive = CardDefinition::sorcery(OracleId::new("test-archive"), "Test Archive", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::GreatestForPlayers {
                        players: PlayerRef::EachPlayer,
                        amount: Box::new(count_this_way(this_way(EventKind::Discarded))),
                    },
                },
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, archive)
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Archive").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Rules 608.2c / 400.7: "if you return four or more nontoken permanents you
/// control this way" (Flood of Tears): counted by who controlled them as
/// they left, tokens and other players' permanents not included.
#[test]
fn count_what_this_way_moved_by_its_prior_controller() {
    let flood = CardDefinition::sorcery(OracleId::new("test-flood"), "Test Flood", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent().not_type(CardType::Land),
            )),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count_this_way(
                        EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Battlefield)
                            .object(ObjectFilter::permanent().you_control().token(false)),
                    ),
                    n: 3,
                },
                Effect::gain_life(5),
            ),
        ]),
    );
    let position = |mine: &[OracleId]| {
        Scenario::new()
            .card_in_hand(P0, flood.clone())
            .battlefield(P0, mine)
            .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
            .build()
    };
    let flooded = |s: GameState| {
        let card = s.find_in_hand_named(P0, "Test Flood").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
            .player(P0)
            .life
    };
    assert_eq!(flooded(position(&[BEAR_CUB, SAVANNAH_LIONS, FOREST])), 20);
    assert_eq!(
        flooded(position(&[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])),
        25
    );
}

/// Rules 115.1 / 601.2c / 608.2c: "for each player, choose target
/// permanent that player controls. Those players sacrifice those
/// permanents. Each player who sacrificed a permanent this way ..."
/// (Vaevictis Asmadi): a player controlling nothing gets no target
/// (`TargetSpec::if_able`).
#[test]
fn each_player_who_did_it_this_way() {
    let vaevictis = CardDefinition::sorcery(OracleId::new("test-vae"), "Test Vae", "{0}").spell(
        vec![
            TargetSpec::permanent().you_control().if_able(),
            TargetSpec::permanent()
                .opponent_controls()
                .if_able()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::sacrifice_by(Objects::EachTarget, PlayerRef::EachPlayer),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Happened {
                        event: this_way(EventKind::Sacrificed),
                        window: Window::ThisResolution,
                    },
                    Effect::GainLife {
                        player: PlayerRef::ThatPlayer,
                        amount: Amount::Fixed(3),
                    },
                )),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, vaevictis)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Vae").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Unchosen, Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 23));
}

fn names_in(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Rule 608.2c: "that player exiles the top four cards of their library.
/// If two or more of those cards have the same name, repeat this process"
/// (Scalpelexis): the condition is judged on each round's cards.
#[test]
fn repeat_a_process_while_its_condition_holds() {
    let those = || Objects::named("exiled");
    let scalpel = CardDefinition::sorcery(OracleId::new("test-scalpel"), "Test Scalpel", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::RepeatWhile {
                effect: Box::new(
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(2)),
                    })
                    .named("exiled"),
                ),
                condition: Condition::Not(Box::new(Condition::AmountEquals {
                    amount: Amount::Minus(
                        Box::new(Amount::Aggregate {
                            over: those(),
                            what: Aggregate::Count,
                        }),
                        Box::new(Amount::Aggregate {
                            over: those(),
                            what: Aggregate::DistinctNames,
                        }),
                    ),
                    n: 0,
                })),
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, scalpel)
        .library(
            P1,
            &[
                FOREST, FOREST, ISLAND, ISLAND, BEAR_CUB, FOREST, ISLAND, ISLAND,
            ],
        )
        .build();
    let card = s.find_in_hand_named(P0, "Test Scalpel").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.exile.len(), 6, "two pairs, then two different cards");
    assert_eq!(
        names_in(&s, &s.player(P1).library),
        vec!["Island", "Island"]
    );
}

/// Rule 105.1: "if two nonland cards that share a color were milled this
/// way, repeat this process" (Sphinx's Tutelage).
#[test]
fn the_greatest_number_sharing_a_color() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, LLANOWAR_ELVES, SAVANNAH_LIONS, FOREST])
        .build();
    let count = |filter: ObjectFilter| {
        s.evaluate_amount(
            &Amount::Aggregate {
                over: Objects::Matching(filter),
                what: Aggregate::GreatestNumberSharingAColor,
            },
            P0,
            None,
        )
    };
    assert_eq!(count(ObjectFilter::card_in_graveyard()), 2, "two green");
    assert_eq!(
        count(ObjectFilter::card_in_graveyard().named("Savannah Lions")),
        1
    );
}

/// Rule 608.2n: "Beacon of Destruction deals 5 damage to any target.
/// Shuffle Beacon of Destruction into its owner's library": the spell
/// moves its own card as it resolves, and nothing moves it again.
#[test]
fn a_spell_moves_its_own_card_as_it_resolves() {
    let beacon = CardDefinition::instant(OracleId::new("test-beacon"), "Test Beacon", "{0}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, beacon)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Beacon").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
    assert!(s.stack.is_empty());
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(names_in(&s, &s.player(P0).library).contains(&"Test Beacon".to_string()));
}

/// Rules 608.2c / 701.9a: "draw two cards, then discard one of them"
/// (Soldevi Sage): the discard is among the cards drawn this way.
#[test]
fn discard_one_of_the_cards_drawn() {
    let sage = CardDefinition::sorcery(OracleId::new("test-sage"), "Test Sage", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2).named("drawn"),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand().among(Objects::named("drawn")),
                1,
            )
            .named("chosen"),
            Effect::DiscardObjects(Objects::named("chosen")),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, sage)
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Sage").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "not the Bear Cub");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(names_in(&s, &s.player(P0).hand).len(), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Rule 608.2n: "return Molten Birth to its owner's hand": the resolving
/// spell's card goes to the hand, not the graveyard.
#[test]
fn a_spell_returns_its_own_card_to_hand() {
    let birth = CardDefinition::sorcery(OracleId::new("test-birth"), "Test Birth", "{0}")
        .spell(vec![], Effect::ReturnToHand(Objects::This));
    let s = Scenario::new().card_in_hand(P0, birth).build();
    let card = s.find_in_hand_named(P0, "Test Birth").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.stack.is_empty());
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.find_in_hand_named(P0, "Test Birth").is_some());
}

/// Rule 608.2h: "Return target creature card from your graveyard to your
/// hand. ... deals damage equal to that card's power": the card left the
/// graveyard earlier in the resolution, so its power is its last known
/// information there (a 4/4 deals 4).
#[test]
fn a_moved_targets_quantity_uses_its_last_known_information() {
    let spell = CardDefinition::sorcery(OracleId::new("test-lki-power"), "Test Lki", "{0}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            ),
            TargetSpec::creature(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .graveyard(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let card = s.find_in_hand_named(P0, "Test Lki").unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(angel), Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "4 damage kills the 3/3"
    );
}

/// Rule 608.2h: "destroy [targets]. For each of those that was green, ..."
/// — targets that left the battlefield earlier in the resolution are judged
/// as they last existed there; one that survives is judged as it is.
#[test]
fn each_of_those_targets_is_judged_as_it_last_existed() {
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Test Purge", "{0}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among_targets()
                            .color(Color::Green),
                    ),
                    what: Aggregate::Count,
                },
            },
        ]),
    );
    let tough = CardDefinition::creature(
        OracleId::new("test-indestructible-elf"),
        "Test Elf",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .card_in_hand(P0, purge)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .permanent(P1, tough)
        .build();
    let purge = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let elf = s.find_on_battlefield_named(P1, "Test Elf").unwrap();
    let targets = [bears, angel, elf].map(Target::Object).to_vec();
    let s = resolve_top(&cast_from(&s, P0, purge, targets, Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        s.player(P0).life,
        22,
        "the destroyed Bears and the surviving Elf are green"
    );
}

/// Rule 101.2: "spells and abilities your opponents control can't cause you
/// to discard cards or sacrifice permanents": an opponent's discard and
/// edict do nothing to the protected player; their own effects still work.
#[test]
fn opponents_cant_make_you_discard_or_sacrifice() {
    let ward = CardDefinition::enchantment(OracleId::new("test-ward"), "Test Ward", "{0}")
        .with_ability(Ability::Static(StaticAbility::opponents_cant_cause_you_to(
            true, true,
        )));
    let mind_rot = CardDefinition::sorcery(OracleId::new("test-rot"), "Test Rot", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: Some(Amount::Fixed(1)),
        },
    );
    let edict = CardDefinition::sorcery(OracleId::new("test-edict"), "Test Edict", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, ward)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .card_in_hand(P1, mind_rot)
        .card_in_hand(P1, edict)
        .build();
    let rot = s.find_in_hand_named(P1, "Test Rot").unwrap();
    let after = resolve_top(
        &cast_from(&s, P1, rot, vec![Target::Player(P0)], Payment::from_pool()).unwrap(),
    );
    assert!(after.pending.is_none());
    assert!(after.find_in_hand(P0, &FOREST).is_some(), "no discard");
    let edict = s.find_in_hand_named(P1, "Test Edict").unwrap();
    let after = resolve_top(
        &cast_from(
            &s,
            P1,
            edict,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        after.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "no sacrifice"
    );
}

/// Rule 608.2c: "Look at the top three cards of your library. Put one of
/// them into your graveyard and the rest into your hand."
#[test]
fn the_rest_of_the_looked_at_cards_go_into_their_owners_hand() {
    let spell = CardDefinition::sorcery(OracleId::new("test-sift"), "Test Sift", "{0}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: mtg_engine::effect::CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: mtg_engine::effect::CardDestination::Graveyard,
            rest: mtg_engine::effect::RestDestination::Hand,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Sift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let first = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates[0],
        other => panic!("{other:?}"),
    };
    let s = choose(&s, P0, vec![first]);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "the chosen card and the sorcery"
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rule 608.2d: "choose ... at random": only among the options whose
/// condition holds; none if no condition holds.
#[test]
fn a_choice_at_random_is_among_the_options_that_apply() {
    let spell = |options: Vec<(Condition, Effect)>| {
        CardDefinition::sorcery(OracleId::new("test-dice"), "Test Dice", "{0}")
            .spell(vec![], Effect::AtRandom(options))
    };
    let never = || Condition::AmountAtLeast {
        amount: Amount::Fixed(0),
        n: 1,
    };
    let always = || Condition::AmountAtLeast {
        amount: Amount::Fixed(1),
        n: 1,
    };
    for _ in 0..5 {
        let s = Scenario::new()
            .card_in_hand(
                P0,
                spell(vec![
                    (never(), Effect::gain_life(5)),
                    (always(), Effect::gain_life(2)),
                ]),
            )
            .build();
        let card = s.find_in_hand_named(P0, "Test Dice").unwrap();
        let life = s.player(P0).life;
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, life + 2);
    }
    let s = Scenario::new()
        .card_in_hand(P0, spell(vec![(never(), Effect::gain_life(5))]))
        .build();
    let card = s.find_in_hand_named(P0, "Test Dice").unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, life);
}

/// Rules 608.2n, 614.1a, 611.2f: "the next time you cast an instant or
/// sorcery spell from your hand this turn, put that card into your hand
/// instead of into your graveyard as it resolves": the next such spell
/// returns to its owner's hand as it resolves; one countered still goes to
/// the graveyard, and the effect is used up by the first spell.
#[test]
fn rule_608_2n_put_into_your_hand_instead_as_it_resolves() {
    let master = CardDefinition::creature(
        OracleId::new("test-grand-master"),
        "Test Grand Master",
        "{1}{W}",
        &["Monk"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{R}").unwrap())],
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .cast_from_hand(),
                ability: Box::new(Ability::Static(StaticAbility::ToHandAsItResolves)),
            },
        )
        .with_text("{R}: The next time you cast an instant or sorcery spell from your hand this turn, put that card into your hand instead of into your graveyard as it resolves."),
    );
    let s = Scenario::new()
        .permanent(P0, master)
        .battlefield(P0, &[MOUNTAIN; 5])
        .battlefield(P1, &[ISLAND; 2])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .hand(P1, &[COUNTERSPELL])
        .build();
    let master = s
        .find_on_battlefield_named(P0, "Test Grand Master")
        .unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s =
        resolve_top(&activate(&s, P0, master, 0, vec![], Payment::tap(&mountains[..1])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..2]),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.find_in_hand(P0, &LIGHTNING_BOLT).is_some(),
        "back to hand"
    );
    // Used up: Shock goes to the graveyard.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[2..3]),
    ));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    // Again, but countered: the graveyard.
    let s =
        resolve_top(&activate(&s, P0, master, 0, vec![], Payment::tap(&mountains[3..4])).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[4..5]),
    )
    .unwrap();
    let spell = *s
        .stack
        .last()
        .map(|e| match e.source {
            mtg_engine::stack::StackSource::Spell(id) => id,
            _ => panic!(),
        })
        .as_ref()
        .unwrap();
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::tap(&islands),
    )));
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some(),
        "countered"
    );
    assert_eq!(s.player(P1).life, 15);
}

/// Rule 404.2: a graveyard's order normally can't change, but "reorder
/// your graveyard as you choose" (Fossil Find) lets its owner arrange all
/// of it: the first card named ends up on top.
#[test]
fn rule_404_2_reordering_a_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FOSSIL_FIND])
        .graveyard(P0, &[ISLAND, BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &FOSSIL_FIND, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1, "one returned at random");
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ArrangeGraveyard { cards },
        ..
    }) = s.pending.clone()
    else {
        panic!("the graveyard to arrange: {:?}", s.pending);
    };
    // Fossil Find is still on the stack (rule 608.2n).
    assert_eq!(cards.len(), 2);
    assert!(queries::pending_description(&s).is_some());
    let partial = GameAction::ChooseObjects {
        player: P0,
        objects: cards[..1].to_vec(),
    };
    assert!(apply(&s, partial, &ApplyFlags::NONE).is_err());
    let wanted: Vec<ObjectId> = cards.iter().rev().copied().collect();
    let s = choose(&s, P0, wanted.clone());
    let yard = &s.player(P0).graveyard;
    assert_eq!(yard.len(), 3, "with Fossil Find on top of it after");
    assert_eq!(yard[1], wanted[0], "first named on top");
    assert_eq!(yard[0], wanted[1]);
}

/// Rules 608.2c / 608.2d: "Reveal the top card of your library and put
/// that card into your hand. You lose life equal to its mana value. You
/// may repeat this process any number of times" (Ad Nauseam): the first
/// pass is mandatory, each further one is the controller's yes, and they
/// may keep going below 1 life (they lose only when state-based actions
/// are checked after it resolves).
#[test]
fn rule_608_2c_you_may_repeat_this_process() {
    let nauseam = CardDefinition::instant(OracleId::new("test-nauseam"), "Nauseam", "{0}").spell(
        vec![],
        Effect::may_repeat(Effect::seq(vec![
            Effect::ReturnToHand(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("returned"),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("returned"),
                    what: Quantity::ManaValue,
                },
            },
        ])),
    );
    let s = Scenario::new()
        .card_in_hand(P0, nauseam)
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .life(P0, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Nauseam").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 3, "the Bears, mana value 2");
    assert_prompt_readable("repeat this process", &s);
    let again = option(&s, P0, 1);
    assert_eq!(again.player(P0).life, -1, "the Hill Giant: 4 more");
    assert_eq!(
        again.player(P0).status,
        PlayerStatus::InGame,
        "still asked again"
    );
    let stop = option(&again, P0, 0);
    assert_eq!(
        stop.player(P0).status,
        PlayerStatus::Lost,
        "704.5a once it resolves"
    );
    let stop = option(&s, P0, 0);
    assert_eq!(stop.player(P0).hand.len(), 1);
    assert_eq!(stop.player(P0).life, 3);
}

/// Rules 608.2c / 118.12: "Target opponent chooses a card in your
/// graveyard. You may pay {B}. If you do, repeat this process except that
/// player can't choose a card already chosen. Then put the last chosen
/// card into your hand" (Shrouded Lore).
#[test]
fn rule_608_2c_repeat_this_process_by_paying() {
    let unchosen = ObjectFilter::card_in_graveyard()
        .you_own()
        .with(Predicate::Not(Box::new(Predicate::Is(Objects::named(
            "chosen so far",
        )))));
    let lore = CardDefinition::sorcery(OracleId::new("test-lore"), "Lore", "{0}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::may_repeat(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: unchosen,
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("picked"),
                Effect::call(
                    "chosen so far",
                    Objects::Matching(ObjectFilter::card_in_graveyard().any_of(vec![
                        ObjectFilter::card_in_graveyard().among(Objects::named("chosen so far")),
                        ObjectFilter::card_in_graveyard().among(Objects::named("picked")),
                    ])),
                ),
            ]))
            .paying(ResolutionCost::Mana {
                mana: ManaCost::parse("{B}").unwrap(),
                life: 0,
            })
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, lore)
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Lore").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );

    let s = choose(&s, P1, vec![bears]);
    // P0 pays {B}: P1 chooses again, but not the Bears.
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a card already chosen"
    );
    let s = choose(&s, P1, vec![giant]);
    // No more {B}: the last chosen card, the Hill Giant, goes to hand.
    let s = pay(&s, P0, None);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// "Exile enchanted creature and all Auras attached to it. At the beginning
/// of the next end step, return that card to the battlefield under its
/// owner's control. If you do, return the other cards exiled this way to
/// the battlefield under their owners' control attached to that creature."
fn test_flicker() -> CardDefinition {
    let auras_on_it = || {
        ObjectFilter::permanent()
            .subtype("Aura")
            .with(Predicate::AttachedTo(Box::new(ObjectFilter::attached())))
    };
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let exiled_this_way =
        || ObjectFilter::in_zone(FilterZone::Exile).among(Objects::named("exiled"));
    CardDefinition::aura(
        OracleId::new("test-flicker"),
        "Test Flicker",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::seq(vec![
            Effect::call("enchanted", Objects::Attached),
            Effect::exile(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Battlefield)
                    .any_of(vec![ObjectFilter::attached(), auras_on_it()]),
            ))
            .named("exiled"),
            // Rule 400.7j: the others are the exiled cards other than the
            // one the enchanted creature became.
            Effect::call(
                "remembered",
                Objects::Matching(
                    exiled_this_way().except(any().became(Objects::named("enchanted"))),
                ),
            ),
            Effect::Delayed {
                at: mtg_engine::state::DelayedAt::NextEndStep,
                effect: Box::new(Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(
                            exiled_this_way().except(any().among(Objects::named("remembered"))),
                        ),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }
                    .named("entered"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("entered"),
                            filter: ObjectFilter::permanent(),
                        },
                        Effect::PutOntoBattlefield {
                            what: Objects::named("remembered"),
                            owner_controls: true,
                            under: None,
                            attached_to: Some(Objects::named("entered")),
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ])),
                targets: vec![],
                this_turn: false,
            },
        ]),
    ))
}

/// Rules 603.7c, 400.7j, 303.4f, 610.3c: a delayed triggered ability that
/// remembers two groups of exiled cards (the tracked ones and the rest of
/// those moved) returns the creature card, then the Auras attached to it;
/// if the creature didn't return (a token ceased to exist, 111.8), the
/// Auras stay exiled.
#[test]
fn rule_603_7c_a_delayed_trigger_remembers_two_groups_of_exiled_cards() {
    let flickered = |host: Option<CardDefinition>| {
        let mut b = Scenario::new().battlefield(P0, &[BEAR_CUB]);
        if let Some(token) = host.clone() {
            b = b.permanent(P0, token);
        }
        let mut s = b
            .permanent(P0, test_flicker())
            .battlefield(P1, &[BLANCHWOOD_ARMOR])
            .build();
        let host = match host {
            Some(_) => s.find_on_battlefield_named(P0, "Test Spirit").unwrap(),
            None => s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        };
        let flicker = s.find_on_battlefield_named(P0, "Test Flicker").unwrap();
        let armor = s.find_on_battlefield(P1, &BLANCHWOOD_ARMOR).unwrap();
        s.object_mut(flicker).unwrap().attached_to = Some(host);
        s.object_mut(armor).unwrap().attached_to = Some(host);
        resolve_top(&activate(&s, P0, flicker, 1, vec![], Payment::default()).unwrap())
    };
    let s = flickered(None);
    assert_eq!(s.exile.len(), 3, "the creature and both Auras");
    let back = advance_until(&s, |s| s.battlefield.len() == 3 || s.turn.number == 2);
    let bear = back.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let flicker = back.find_on_battlefield_named(P0, "Test Flicker").unwrap();
    let armor = back.find_on_battlefield(P1, &BLANCHWOOD_ARMOR).unwrap();
    assert_eq!(back.object(flicker).unwrap().attached_to, Some(bear));
    assert_eq!(back.object(armor).unwrap().attached_to, Some(bear));
    assert_eq!(back.object(armor).unwrap().controller, P1, "its owner's");

    // A token creature ceases to exist in exile: the Auras stay exiled.
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1);
    let s = flickered(Some(token));
    assert_eq!(s.exile.len(), 2, "the token is gone");
    let after = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(after.exile.len(), 2, "the Auras stay exiled");
    assert_eq!(after.battlefield.len(), 1, "only the Bear Cub");
}

/// Rules 400.7j / 608.2h: after each way an effect moves its target, a
/// later instruction asks where `Target(0)` is. 400.7j lets the rest of the
/// effect find an object it moved to a public zone; 608.2h says what "it"
/// means then: the object in the zone the text expects it in, else its last
/// known information. So `Target(0)` follows a target moved where the rest
/// of the effect expects it (exiled: "the exiled card", "return it";
/// put onto the battlefield), and not one destroyed, sacrificed or put into
/// a graveyard ("destroy target creature; its controller ...": as it last
/// existed on the battlefield), nor one moved to a hidden zone (hand,
/// library: 400.7j covers public zones only). The card such a move put
/// somewhere is "the card [moved] this way", `Objects::LastMoved`.
#[test]
fn rule_400_7j_608_2h_which_moves_of_a_target_it_follows() {
    let to_bf = || TargetSpec::creature();
    let in_gy =
        || TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature));
    let cases: Vec<(&str, TargetSpec, Effect, FilterZone, bool)> = vec![
        (
            "exile",
            to_bf(),
            Effect::exile(Objects::Target(0)),
            FilterZone::Exile,
            true,
        ),
        (
            "exile with this",
            to_bf(),
            Effect::ExileWithSource(Objects::Target(0)),
            FilterZone::Exile,
            true,
        ),
        (
            "destroy",
            to_bf(),
            Effect::Destroy(Objects::Target(0)),
            FilterZone::Graveyard,
            false,
        ),
        (
            "sacrifice",
            to_bf(),
            Effect::Sacrifice {
                what: Objects::Target(0),
                player: None,
            },
            FilterZone::Graveyard,
            false,
        ),
        (
            "put into the graveyard",
            to_bf(),
            Effect::PutIntoGraveyard(Objects::Target(0)),
            FilterZone::Graveyard,
            false,
        ),
        (
            "put onto the battlefield",
            in_gy(),
            Effect::put_onto_battlefield(Objects::Target(0)),
            FilterZone::Battlefield,
            true,
        ),
        (
            "return to hand",
            to_bf(),
            Effect::ReturnToHand(Objects::Target(0)),
            FilterZone::Hand,
            false,
        ),
        (
            "put into the library",
            to_bf(),
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            FilterZone::Library,
            false,
        ),
    ];
    let mut wrong = vec![];
    for (name, spec, effect, zone, found) in cases {
        let spell =
            CardDefinition::sorcery(OracleId::new("test-move-then-ask"), "Test Move", "{0}").spell(
                vec![spec],
                Effect::seq(vec![
                    effect,
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::in_zone(zone),
                        },
                        Effect::gain_life(1),
                    ),
                ]),
            );
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &[HILL_GIANT])
            .card_in_hand(P0, spell)
            .build();
        let target = if zone == FilterZone::Battlefield {
            s.find_in_graveyard(P0, &HILL_GIANT).unwrap()
        } else {
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()
        };
        let card = s.find_in_hand_named(P0, "Test Move").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(target)],
                Payment::default(),
            )
            .unwrap(),
        );
        if (s.player(P0).life == 21) != found {
            wrong.push(name);
        }
    }
    assert!(
        wrong.is_empty(),
        "Target(0) followed wrongly after: {wrong:?}"
    );
}

/// Rules 400.7j / 608.2c: "return target card from your graveyard to your
/// hand. If you return a nonland card this way, ...": the card returned
/// this way is `Objects::LastMoved`, found in the hand it went to.
#[test]
fn rule_608_2c_the_card_returned_to_hand_this_way_is_last_moved() {
    let spell =
        CardDefinition::sorcery(OracleId::new("test-return-then-ask"), "Test Return", "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("returned"),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    },
                    Effect::gain_life(1),
                ),
            ]),
        );
    for (card, gains) in [(HILL_GIANT, true), (FOREST, false)] {
        let s = Scenario::new()
            .graveyard(P0, std::slice::from_ref(&card))
            .card_in_hand(P0, spell.clone())
            .build();
        let target = s.find_in_graveyard(P0, &card).unwrap();
        let spell = s.find_in_hand_named(P0, "Test Return").unwrap();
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
        assert!(s.find_in_hand(P0, &card).is_some());
        assert_eq!(s.player(P0).life == 21, gains);
    }
}

/// Rules 608.2c / 118.12a: "flip a coin. If you lose the flip, lose 1 life
/// unless you pay {1} and repeat this process": each payment goes through
/// the whole process again; declining, or winning, ends it.
#[test]
fn rule_608_2c_paying_to_repeat_a_process() {
    let scales = || {
        CardDefinition::sorcery(OracleId::new("test-scales"), "Scales", "{0}").spell(
            vec![],
            Effect::Process(Box::new(Effect::flip_coin(
                Some(Effect::gain_life(1)),
                Some(Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: ManaCost::parse("{1}").unwrap(),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::RepeatProcess)),
                    otherwise: Some(Box::new(Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    })),
                }),
            ))),
        )
    };
    let mut paid_and_won = false;
    let mut paid_and_lost = false;
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .card_in_hand(P0, scales())
            .mana(P0, ManaType::Red, 9)
            .build();
        let id = s.find_in_hand_named(P0, "Scales").unwrap();
        let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
        if s.pending.is_none() {
            assert_eq!(s.player(P0).life, 21);
            continue;
        }
        assert_eq!(pay(&s, P0, None).player(P0).life, 19);
        let s = pay(&s, P0, Some(Payment::from_pool()));
        assert_eq!(s.player(P0).mana_pool.total(), 8);
        if s.pending.is_some() {
            paid_and_lost = true;
            assert_eq!(pay(&s, P0, None).player(P0).life, 19);
        } else {
            paid_and_won = true;
            assert_eq!(s.player(P0).life, 21);
        }
    }
    assert!(paid_and_won && paid_and_lost);
}

/// "[Player] guesses whether [so]" (rule 608.2d): the guess is theirs, with
/// words of its own, and the choices after it the controller's again.
#[test]
fn a_player_guesses() {
    let effect = Effect::guesses(
        PlayerRef::EachOpponent,
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().you_control()),
                what: Aggregate::Count,
            },
            n: 1,
        },
        Effect::Optional {
            effect: Box::new(Effect::gain_life(5)),
        },
        Effect::gain_life(1),
    );
    let spell =
        CardDefinition::sorcery(OracleId::new("test-guess"), "Guess", "{0}").spell(vec![], effect);
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Guess").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(
        queries::choice_labels(&s),
        ["Guess that it is so", "Guess that it isn't so"]
    );
    assert_eq!(option(&s, P1, 0).player(P0).life, 21);
    let s = option(&s, P1, 1);
    assert_eq!(s.pending.as_ref().unwrap().player(), P0);
    assert_eq!(option(&s, P0, 1).player(P0).life, 25);
}

/// "Reveals cards from the top of their library until an artifact card or X
/// cards are revealed, whichever comes first" (rule 701.20a).
#[test]
fn reveal_until_a_card_or_so_many() {
    let spell = |x: i32| {
        let any = || ObjectFilter::in_zone(FilterZone::Any);
        CardDefinition::sorcery(OracleId::new("test-dissect"), "Dissect", "{0}").spell(
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::EachOpponent,
                filter: any().any_of(vec![
                    any().with_type(CardType::Artifact),
                    any().amount_for_it_at_least(
                        Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::CardsAboveItInLibrary,
                        },
                        x - 1,
                    ),
                ]),
                destination: mtg_engine::effect::CardDestination::Exile,
                rest: mtg_engine::effect::RestDestination::Graveyard,
                count: None,
                choose: None,
            },
        )
    };
    let after = |x: i32| {
        let s = Scenario::new()
            .library(P1, &[FOREST, GRIZZLY_BEARS, SOL_RING, FOREST])
            .card_in_hand(P0, spell(x))
            .build();
        let card = s.find_in_hand_named(P0, "Dissect").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let exiled = s
            .object(exiled_owned_by(&s, P1)[0])
            .unwrap()
            .card
            .name
            .to_string();
        (exiled, s.player(P1).graveyard.len())
    };
    assert_eq!(after(2), ("Grizzly Bears".to_string(), 1));
    assert_eq!(after(3), ("Sol Ring".to_string(), 2));
    assert_eq!(after(9), ("Sol Ring".to_string(), 2));
}

/// Rules 603.6a / 614.12: "reveal cards ... until you reveal that many
/// creature cards, put all [of them] onto the battlefield": they enter at the
/// same time, so each sees the others enter, and none is there for another's
/// "as this enters".
#[test]
fn cards_revealed_until_so_many_enter_at_the_same_time() {
    let spell = CardDefinition::sorcery(OracleId::new("test-morph"), "Morph", "{0}").spell(
        vec![],
        Effect::RevealUntil {
            player: PlayerRef::Controller,
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            destination: mtg_engine::effect::CardDestination::Battlefield,
            rest: mtg_engine::effect::RestDestination::ShuffleLibrary,
            count: Some(Amount::Fixed(3)),
            choose: None,
        },
    );
    let creature = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{1}",
            &[],
            1,
            1,
        )
    };
    let warden = creature("Warden").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature enters, you gain 1 life."),
    );
    let s = Scenario::new()
        .card_in_library(P0, warden.clone())
        .card_in_library(P0, warden)
        .card_in_library(P0, creature("Maw").with_ability(Ability::devour(1)))
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Morph").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none(), "nothing to devour: {:?}", s.pending);
    assert_eq!(s.battlefield.len(), 3);
    assert_eq!(s.stack.len(), 4, "each Warden saw the other two");
}

/// P0's Master ("triggered abilities you control can't cause you to
/// sacrifice or exile creature tokens you control"), a creature token of
/// theirs, `more`, and this ability of an artifact of theirs.
fn with_the_master(ability: Ability, more: impl FnOnce(Scenario) -> Scenario) -> GameState {
    let master = CardDefinition::creature(
        OracleId::new("test-master"),
        "Test Master",
        "{0}",
        &[],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CantCauseYouTo {
        causes: mtg_engine::ability::Causes::YourTriggeredAbilities,
        discard: false,
        sacrifice: true,
        exile: true,
        objects: Some(ObjectFilter::creature().token(true).you_control()),
    }));
    let mut token = CardDefinition::creature(
        OracleId::new("test-token"),
        "Test Token",
        "",
        &["Dalek"],
        3,
        3,
    );
    token.is_token = true;
    more(
        Scenario::new()
            .permanent(P0, master)
            .permanent(P0, token)
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("test-gadget"), "Test Gadget", "{0}")
                    .with_ability(ability),
            ),
    )
    .build()
}

fn here(s: &GameState, name: &str) -> bool {
    s.find_on_battlefield_named(P0, name).is_some()
}

fn use_gadget(s: &GameState) -> GameState {
    let gadget = s.find_on_battlefield_named(P0, "Test Gadget").unwrap();
    resolve_top(&activate(s, P0, gadget, 0, vec![], Payment::default()).unwrap())
}

/// Rule 101.2: "triggered abilities you control can't cause you to sacrifice
/// or exile creature tokens you control": not their triggered abilities,
/// one that takes the Master at the same time or a delayed one included;
/// other permanents, and what an activated ability does, aren't stopped.
#[test]
fn your_triggered_abilities_cant_make_you_sacrifice_or_exile_tokens() {
    let all = || Objects::Matching(ObjectFilter::creature().you_control());
    for effect in [Effect::sacrifice(all()), Effect::exile(all())] {
        let s = with_the_master(
            Ability::triggered(Trigger::your_upkeep(), vec![], effect.clone()),
            at_upkeep,
        );
        let s = resolve_top(&to_upkeep_trigger(&s));
        assert!(here(&s, "Test Token"));
        assert!(!here(&s, "Test Master"));
        let s = use_gadget(&with_the_master(
            Ability::activated(vec![], vec![], effect.clone()),
            |s| s,
        ));
        assert!(!here(&s, "Test Token"), "an activated ability can");
        let delayed = Effect::delayed(mtg_engine::state::DelayedAt::NextEndStep, effect);
        let s = use_gadget(&with_the_master(
            Ability::activated(vec![], vec![], delayed),
            |s| s,
        ));
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        assert!(here(&resolve_top(&s), "Test Token"), "a delayed trigger");
    }
}

fn at_upkeep(s: Scenario) -> Scenario {
    s.step(Step::Untap).unknown_library(P0, 5)
}

/// Rule 101.2 (as Sigarda, Host of Herons's rulings have it): a player who
/// can't be made to sacrifice something isn't given the option either; the
/// costs of what's cast or activated meanwhile can still be paid with it.
#[test]
fn what_cant_be_sacrificed_for_a_trigger_can_pay_other_costs() {
    let sacrifices = Effect::PlayerSacrifices {
        player: PlayerRef::Controller,
        filter: ObjectFilter::creature(),
        count: Amount::Fixed(1),
    };
    let s = with_the_master(
        Ability::triggered(Trigger::your_upkeep(), vec![], sacrifices),
        |s| at_upkeep(s).battlefield(P0, &[GRIZZLY_BEARS]),
    );
    let s = resolve_top(&to_upkeep_trigger(&s));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let token = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    assert_eq!(candidates.len(), 2);
    assert!(!candidates.contains(&token));
    // Cast while the trigger resolves, its additional cost sacrificing the
    // token.
    let rite = CardDefinition::sorcery(OracleId::new("test-rite"), "Test Rite", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(vec![], Effect::gain_life(5));
    let casts = Effect::may_cast(
        Objects::Matching(ObjectFilter::card_in_hand().you_control()),
        true,
    );
    let s = with_the_master(
        Ability::triggered(Trigger::your_upkeep(), vec![], casts),
        |s| at_upkeep(s).card_in_hand(P0, rite),
    );
    let s = resolve_top(&to_upkeep_trigger(&s));
    let rite = s.find_in_hand_named(P0, "Test Rite").unwrap();
    let token = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    let s = cast_from(
        &s,
        P0,
        rite,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(token)],
            ..free()
        },
    )
    .unwrap();
    assert!(!here(&s, "Test Token"));
    assert_eq!(resolve_stack(&s).player(P0).life, 25);
}

/// Rule 101.2: a permanent sacrificed for mana while an opponent's ability
/// that asks to be paid resolves is sacrificed for its own ability's cost.
#[test]
fn a_mana_abilitys_cost_isnt_caused_by_what_is_resolving() {
    let steadfast = CardDefinition::enchantment(OracleId::new("test-stead"), "Steadfast", "{0}")
        .with_ability(Ability::Static(StaticAbility::opponents_cant_cause_you_to(
            true, true,
        )));
    let treasure = CardDefinition::artifact(OracleId::new("test-hoard"), "Hoard", "{0}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::add_mana(ManaType::Colorless),
            )
        }));
    let leak = CardDefinition::instant(OracleId::new("test-leak"), "Leak", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{1}").unwrap(),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, steadfast)
        .permanent(P1, treasure)
        .card_in_hand(
            P1,
            CardDefinition::artifact(OracleId::new("test-toy"), "Toy", "{0}"),
        )
        .card_in_hand(P0, leak)
        .build();
    let toy = s.find_in_hand_named(P1, "Toy").unwrap();
    let s = cast_from(&s, P1, toy, vec![], Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let leak = s.find_in_hand_named(P0, "Leak").unwrap();
    let toy = spell_at(&s, 0);
    let s = cast_from(&s, P0, leak, vec![Target::Object(toy)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let hoard = s.find_on_battlefield_named(P1, "Hoard").unwrap();
    let s = pay(&s, P1, Some(Payment::tap(&[hoard])));
    assert!(s.find_on_battlefield_named(P1, "Hoard").is_none());
    assert!(
        resolve_stack(&s)
            .find_on_battlefield_named(P1, "Toy")
            .is_some()
    );
}
