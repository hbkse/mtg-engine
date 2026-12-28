//! Rule 601.2c: targets that depend on kicker are announced only if the
//! spell is kicked (Divine Resilience).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn unkicked_divine_resilience_takes_exactly_one_target() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[DIVINE_RESILIENCE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let two = vec![Target::Object(bear), Target::Object(lions)];
    assert!(
        try_cast(
            &s,
            P0,
            &DIVINE_RESILIENCE,
            two.clone(),
            Payment::from_pool()
        )
        .is_err(),
        "the kicker-only targets can't be chosen unkicked"
    );
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &DIVINE_RESILIENCE, two, kicked));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.has_keyword(lions, Keyword::Indestructible));
}

fn battlemage_kicked_with(additional: Vec<AdditionalCost>) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, FIENDISH_PANDA])
        .hand(P0, &[STORMSCAPE_BATTLEMAGE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    try_cast(
        &s,
        P0,
        &STORMSCAPE_BATTLEMAGE,
        vec![],
        Payment {
            additional,
            ..Payment::from_pool()
        },
    )
}

/// Rule 702.33f: "Kicker [A] and/or [B]": each kicker cost may be paid, and
/// "if it was kicked with its [A] kicker" asks about that one only.
#[test]
fn stormscape_battlemage_two_kickers() {
    // Kicked with {2}{B} only: the destroy trigger, not the life gain.
    let s = battlemage_kicked_with(vec![AdditionalCost::KickerAt(1)]).unwrap();
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let panda = s.find_on_battlefield(P1, &FIENDISH_PANDA).unwrap();
    // Rule 608.2j: the white-and-black Panda is black, so not "nonblack".
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(panda)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.stack.is_empty());

    // Kicked with {W} only: just the life.
    let s =
        resolve_top(&battlemage_kicked_with(vec![AdditionalCost::Kicker { times: 1 }]).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());

    // Both: both triggers.
    let s = resolve_top(
        &battlemage_kicked_with(vec![
            AdditionalCost::KickerAt(0),
            AdditionalCost::KickerAt(1),
        ])
        .unwrap(),
    );
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 2);

    // Each kicker is paid at most once.
    assert!(
        battlemage_kicked_with(vec![
            AdditionalCost::KickerAt(0),
            AdditionalCost::Kicker { times: 1 }
        ])
        .is_err()
    );
    assert!(battlemage_kicked_with(vec![AdditionalCost::KickerAt(2)]).is_err());
}

fn twice_kickable() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-twice-kicked"), "Twice Kicked", "{0}")
        .with_ability(Ability::kicker("{1}"))
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TimesKicked,
                    }),
                    3,
                ),
            },
        )
}

/// Rules 702.33d / 702.33f: "for each time it was kicked" counts the kicker
/// costs paid: none, one of them, or both.
#[test]
fn for_each_time_it_was_kicked() {
    let life_after = |additional: Vec<AdditionalCost>| {
        let s = Scenario::new()
            .card_in_hand(P0, twice_kickable())
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let card = s.find_in_hand_named(P0, "Twice Kicked").unwrap();
        let s = cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional,
                ..Payment::from_pool()
            },
        )
        .unwrap();
        resolve_top(&s).player(P0).life
    };
    assert_eq!(life_after(vec![]), 20);
    assert_eq!(life_after(vec![AdditionalCost::KickerAt(1)]), 23);
    assert_eq!(
        life_after(vec![
            AdditionalCost::KickerAt(0),
            AdditionalCost::KickerAt(1)
        ]),
        26
    );
}

/// Rules 702.33d / 601.2b / 601.2h / 106.6: "spend this mana only to cast a
/// kicked spell": the kicker costs are announced before the mana is spent,
/// so the mana pays for the spell kicked and not for it unkicked.
#[test]
fn mana_only_for_a_kicked_spell() {
    let pool = CardDefinition::land(OracleId::new("test-kick-pool"), "Kick Pool").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                restriction: Some(mtg_engine::mana::ManaRestriction {
                    spells: Some(ObjectFilter::spell().kicked()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ),
    );
    let spell = CardDefinition::sorcery(OracleId::new("test-kickable"), "Kickable", "{U}")
        .with_ability(Ability::kicker("{1}"))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, pool)
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield_named(P0, "Kick Pool").unwrap();
    let card = s.find_in_hand_named(P0, "Kickable").unwrap();
    let pay = |additional: Vec<AdditionalCost>| Payment {
        additional,
        ..Payment::tap(&[land])
    };
    assert!(
        cast_from(&s, P0, card, vec![], pay(vec![])).is_err(),
        "the mana can't pay for the spell unkicked"
    );
    let kicked = cast_from(&s, P0, card, vec![], pay(vec![AdditionalCost::KickerAt(0)])).unwrap();
    assert_eq!(resolve_top(&kicked).player(P0).life, 21);
}

/// Rule 702.33a: "a card with a kicker ability" is one with kicker (of
/// any cost, a mana cost or not), in any zone.
#[test]
fn a_card_with_a_kicker_ability() {
    let s = Scenario::new()
        .graveyard(P0, &[DIVINE_RESILIENCE, BEAR_CUB])
        .card_in_graveyard(P0, twice_kickable())
        .build();
    let with = ObjectFilter::card_in_graveyard().with_keyword_ability(KeywordAbility::Kicker, true);
    let mut found: Vec<String> = s
        .objects_matching(&with, P0, None)
        .into_iter()
        .map(|id| s.object(id).unwrap().card.name.clone())
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec!["Divine Resilience".to_string(), twice_kickable().name]
    );
}

/// "Kicker {X}. X can't be 0." with "you gain X life" if kicked.
fn x_kicker() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-x-kicker"), "X Kicker", "{U}")
        .with_ability(Ability::kicker("{X}"))
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::Not(Box::new(Condition::Kicked)),
            Condition::AmountAtLeast {
                amount: Amount::X,
                n: 1,
            },
        ])))
        .spell(
            vec![],
            Effect::If {
                condition: Condition::Kicked,
                then: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                }),
                otherwise: None,
            },
        )
}

/// Rules 702.33a / 107.3a / 601.2b: a kicker cost with {X} announces X
/// when it's paid (and the client is told to ask for it); X is 0 when it
/// isn't kicked, and "X can't be 0" is judged with the kicker announced.
#[test]
fn a_kicker_cost_with_x() {
    let s = Scenario::new()
        .card_in_hand(P0, x_kicker())
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand_named(P0, "X Kicker").unwrap();
    assert!(queries::cast_info(&s, card, false).unwrap().has_x);
    let cast = |x: u32, kicked: bool| {
        let mut payment = Payment::from_pool();
        if kicked {
            payment.additional = vec![AdditionalCost::Kicker { times: 1 }];
        }
        apply(
            &s,
            GameAction::cast(P0, card).x(x).payment(payment).build(),
            &ApplyFlags::NONE,
        )
    };
    let s2 = resolve_top(&cast(3, true).unwrap());
    assert_eq!(s2.player(P0).life, 23);
    assert!(s2.player(P0).mana_pool.is_empty(), "{{U}} and {{3}}");
    assert!(cast(0, true).is_err(), "X can't be 0");
    assert!(cast(2, false).is_err(), "unkicked, X is 0");
    let s2 = resolve_top(&cast(0, false).unwrap());
    assert_eq!(s2.player(P0).life, 20);
}

/// Rules 400.7d / 400.7j / 614.1c: "Kicker—{1}, Discard a creature card. If
/// this was kicked, it enters with flying and with X +1/+1 counters on it,
/// where X is the discarded card's mana value"; 707.10: a copy of the
/// kicked spell refers to the same card.
#[test]
fn rule_400_7d_enters_with_what_was_discarded_for_its_kicker() {
    let pet = CardDefinition::creature(OracleId::new("test-pet"), "Pet", "{0}", &["Test"], 2, 2)
        .with_ability(Ability::kicker_with(vec![
            Cost::Mana(ManaCost::parse("{1}").unwrap()),
            Cost::DiscardMatching(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            ),
        ]))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::DiscardedForCost,
                what: Quantity::ManaValue,
            },
            condition: Some(Condition::Kicked),
        }))
        .with_ability(Ability::as_long_as(
            Condition::Kicked,
            StaticAbility::EntersAs {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                },
            },
        ));
    let watcher = CardDefinition::enchantment(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(Ability::triggered(
            Trigger::enters(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            vec![],
            Effect::gain_life(1),
        ));
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Twin", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let five = CardDefinition::creature(OracleId::new("test-five"), "Five", "{4}{G}", &[], 1, 1);
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, pet)
        .card_in_hand(P0, five)
        .card_in_hand(P0, twin)
        .mana(P0, ManaType::Green, 1)
        .build();
    let find = |s: &GameState, n: &str| s.find_in_hand_named(P0, n).unwrap();
    let (pet, five, twin) = (find(&s, "Pet"), find(&s, "Five"), find(&s, "Twin"));
    let unkicked = resolve_top(&cast_from(&s, P0, pet, vec![], Payment::default()).unwrap());
    let id = unkicked.find_on_battlefield_named(P0, "Pet").unwrap();
    assert_eq!(unkicked.characteristics(id).unwrap().power, Some(2));
    assert!(unkicked.stack.is_empty(), "no flying creature entered");
    let mut payment = kicked(&[]);
    payment.additional.push(AdditionalCost::Discard(five));
    let s = cast_from(&s, P0, pet, vec![], payment).unwrap();
    let spell = spell_at(&s, 0);
    let s = cast_from(
        &s,
        P0,
        twin,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    // The copying spell, then the copy and the original, each with its
    // trigger.
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 22);
    let pets: Vec<i32> = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Pet")
        .map(|id| s.characteristics(*id).unwrap().power.unwrap())
        .collect();
    assert_eq!(pets, vec![7, 7]);
}

/// "Exile target artifact. If this spell was kicked, instead exile target
/// creature", with this kicker.
fn kicked_exile(kicker: Ability) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-kicked-exile"), "Kicked Exile", "{G}")
        .with_ability(kicker)
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .unless_kicked(),
                TargetSpec::creature().if_kicked(),
            ],
            Effect::exile(Objects::Target(0)),
        )
}

/// Rules 601.2b-c / 702.33g: a spell whose only legal targets are those it
/// has when it's kicked can be cast, kicked, and is offered so where its
/// kicker can be paid.
#[test]
fn a_spell_with_targets_only_when_kicked_can_be_cast() {
    let sacrifice = || {
        Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )])
    };
    let cards = [
        (kicked_exile(Ability::kicker("{B}")), vec![ManaType::Black]),
        (kicked_exile(sacrifice()), vec![]),
    ];
    for (card, more) in cards {
        let position = |lands: &[OracleId], more: &[ManaType]| {
            let mut s = Scenario::new()
                .battlefield(P0, lands)
                .battlefield(P1, &[BEAR_CUB])
                .card_in_hand(P0, card.clone())
                .mana(P0, ManaType::Green, 1);
            for kind in more {
                s = s.mana(P0, *kind, 1);
            }
            s.build()
        };
        let s = position(&[WASTES], &more);
        let id = s.find_in_hand_named(P0, "Kicked Exile").unwrap();
        let offered = queries::playable_cards(&s, P0).cards;
        let offered = offered.iter().find(|c| c.object == id).expect("offered");
        let s = apply(&s, offered.action.clone(), &ApplyFlags::NONE).unwrap();
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
        // Not where the kicker can't be paid.
        let s = position(&[], &[]);
        let id = s.find_in_hand_named(P0, "Kicked Exile").unwrap();
        assert!(!queries::can_cast(&s, id, false, None));
    }
}
