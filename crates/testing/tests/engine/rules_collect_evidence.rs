//! Collect evidence (rule 701.59): exile any number of cards from your
//! graveyard with total mana value N or greater (701.59a), not possible
//! without enough (701.59b), linked to "if evidence was collected"
//! (701.59c); as a cost, as an optional additional cost, as a resolution
//! cost and for ward; "whenever you collect evidence".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "{T}, Collect evidence 3: You gain 1 life."
fn detective() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-detective"),
        "Detective",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Tap, Cost::collect_evidence(3)],
        vec![],
        Effect::gain_life(1),
    ))
}

/// "Whenever you collect evidence, you gain 2 life."
fn monitor() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-monitor"), "Monitor", "{1}", &[], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::collects_evidence(Who::You),
            vec![],
            Effect::gain_life(2),
        ))
}

fn evidence(cards: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::default()
    }
}

fn graveyard_card(s: &GameState, card: &OracleId) -> ObjectId {
    s.player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap()
}

/// Rules 701.59 / 701.59a: cards from your graveyard with total mana value N or
/// greater (any number of them; more than N is fine); 701.59b / 118.3:
/// not with less, not twice the same card, not a card elsewhere.
#[test]
fn collect_evidence_as_an_activation_cost() {
    let s = Scenario::new()
        .permanent(P0, detective())
        .graveyard(P0, &[SHOCK, BEAR_CUB, MURDER])
        .graveyard(P1, &[MURDER])
        .build();
    let det = s.find_on_battlefield_named(P0, "Detective").unwrap();
    let shock = graveyard_card(&s, &SHOCK);
    let bear = graveyard_card(&s, &BEAR_CUB);
    let murder = graveyard_card(&s, &MURDER);
    let theirs = s.player(P1).graveyard[0];
    // Total mana value 2: too little.
    assert!(activate(&s, P0, det, 0, vec![], evidence(vec![bear])).is_err());
    // The same card twice doesn't count twice.
    assert!(activate(&s, P0, det, 0, vec![], evidence(vec![shock, shock, shock])).is_err());
    // Only your own graveyard.
    assert!(activate(&s, P0, det, 0, vec![], evidence(vec![theirs])).is_err());
    // Nothing named: nothing collected.
    assert!(activate(&s, P0, det, 0, vec![], Payment::default()).is_err());
    // 1 + 2 = 3.
    let s2 = activate(&s, P0, det, 0, vec![], evidence(vec![shock, bear])).unwrap();
    assert_eq!(s2.player(P0).graveyard, vec![murder]);
    assert_eq!(s2.exile.len(), 2);
    let s2 = resolve_top(&s2);
    assert_eq!(s2.player(P0).life, 21);
    // 3 + 2 = 5: more than N is fine.
    let s3 = activate(&s, P0, det, 0, vec![], evidence(vec![murder, bear])).unwrap();
    assert_eq!(s3.player(P0).graveyard, vec![shock]);
}

/// Rule 701.59a: "whenever you collect evidence" triggers on each
/// collection, as a cost too.
#[test]
fn collecting_evidence_triggers_whenever_you_collect_evidence() {
    let s = Scenario::new()
        .permanent(P0, detective())
        .permanent(P0, monitor())
        .graveyard(P0, &[MURDER])
        .build();
    let det = s.find_on_battlefield_named(P0, "Detective").unwrap();
    let murder = graveyard_card(&s, &MURDER);
    let s = activate(&s, P0, det, 0, vec![], evidence(vec![murder])).unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and the trigger above it");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
}

/// "As an additional cost to cast this spell, you may collect evidence 6.
/// ... If evidence was collected, ..." (rules 118.8b, 701.59c).
fn mask() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-mask"), "Mask", "{U}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
        .spell(
            vec![],
            Effect::If {
                condition: Condition::AdditionalCostPaid,
                then: Box::new(Effect::gain_life(5)),
                otherwise: Some(Box::new(Effect::gain_life(1))),
            },
        )
}

/// Rules 118.8b / 701.59c: the optional cost may be left unpaid; paid,
/// "if evidence was collected" holds. 701.59b: without total mana value 6
/// in the graveyard it can't be paid.
#[test]
fn collect_evidence_as_an_optional_additional_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, mask())
        .graveyard(P0, &[MURDER, MURDER, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mask = s.find_in_hand_named(P0, "Mask").unwrap();
    let ids = s.player(P0).graveyard.clone();
    let paying = |cards: Vec<ObjectId>| Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::CollectEvidence(cards),
        ],
        ..Payment::default()
    };
    // Not paid.
    let unpaid = resolve_top(&act(
        &s,
        GameAction::cast(P0, mask)
            .payment(Payment::default())
            .build(),
    ));
    assert_eq!(unpaid.player(P0).life, 21);
    assert_eq!(unpaid.player(P0).graveyard.len(), 4);
    // 3 + 1 = 4 < 6.
    let short = apply(
        &s,
        GameAction::cast(P0, mask)
            .payment(paying(vec![ids[0], ids[2]]))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(short.is_err());
    // 3 + 3 = 6.
    let paid = act(
        &s,
        GameAction::cast(P0, mask)
            .payment(paying(vec![ids[0], ids[1]]))
            .build(),
    );
    assert_eq!(paid.exile.len(), 2);
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P0).life, 25);
}

/// "When this creature enters, you may collect evidence 4. If you do, you
/// gain 3 life."
fn monitor_resolution() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-watcher"), "Watcher", "{U}", &[], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::collect_evidence(4),
                then: Some(Box::new(Effect::gain_life(3))),
                otherwise: None,
            },
        ))
}

/// Rules 118.12 / 701.59a: "you may collect evidence 4. If you do": the
/// payer names the cards as it resolves, or declines; 701.59b: without
/// enough mana value it isn't offered.
#[test]
fn collect_evidence_as_an_effect_resolves() {
    let base = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .card_in_hand(P0, monitor_resolution())
            .permanent(P0, monitor())
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let w = s.find_in_hand_named(P0, "Watcher").unwrap();
        resolve_top(&resolve_top(
            &cast_from(&s, P0, w, vec![], Payment::default()).unwrap(),
        ))
    };
    let s = base(&[MURDER, SHOCK, BEAR_CUB]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::PayCost {
            collect_evidence, ..
        },
        ..
    }) = &s.pending
    else {
        panic!("expected a pay-cost decision, got {:?}", s.pending);
    };
    assert_eq!(*collect_evidence, Some(4));
    let murder = graveyard_card(&s, &MURDER);
    let shock = graveyard_card(&s, &SHOCK);
    // The request lists the cards with their mana values, as for a cost of
    // casting.
    let request = queries::request(&s).unwrap();
    let queries::Asked::Payment { costs, .. } = request.asked else {
        panic!("expected a payment, got {request:?}");
    };
    let [cost] = &costs[..] else {
        panic!("one thing to name: {costs:?}");
    };
    assert_eq!(cost.kind, queries::CostChoiceKind::CollectEvidence);
    assert_eq!(cost.mana_value, Some(4));
    assert_eq!(cost.candidates, s.player(P0).graveyard);
    assert_eq!(cost.values.iter().sum::<i32>(), 3 + 1 + 2);
    // 3 < 4: refused.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(evidence(vec![murder])),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let paid = pay(&s, P0, Some(evidence(vec![murder, shock])));
    assert_eq!(paid.player(P0).life, 23);
    assert_eq!(paid.player(P0).graveyard.len(), 1);
    assert_eq!(paid.stack.len(), 1, "whenever you collect evidence");
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P0).life, 25);
    // Declined: nothing happens.
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert_eq!(declined.player(P0).graveyard.len(), 3);
    // Rule 701.59b: total mana value 3 can't collect evidence 4.
    let short = base(&[MURDER]);
    assert!(short.pending.is_none());
    assert_eq!(short.player(P0).life, 20);
}

/// Rule 701.59a: collect evidence 0 is collecting evidence, with no cards.
#[test]
fn collect_evidence_zero_still_collects_evidence() {
    let zero = CardDefinition::creature(OracleId::new("test-zero"), "Zero", "{U}", &[], 1, 1)
        .with_ability(Ability::activated(
            vec![Cost::Tap, Cost::collect_evidence(0)],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, zero)
        .permanent(P0, monitor())
        .build();
    let z = s.find_on_battlefield_named(P0, "Zero").unwrap();
    let s = activate(&s, P0, z, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "whenever you collect evidence");
}

/// Rule 702.21a: "Ward—Collect evidence 4": the opponent's spell is
/// countered unless they collect evidence 4 from their own graveyard.
#[test]
fn ward_collect_evidence() {
    let warded = CardDefinition::creature(OracleId::new("test-ferox"), "Ferox", "{2}", &[], 4, 4)
        .with_ability(Ability::ward_with(
            ResolutionCost::collect_evidence(4),
            "Collect evidence 4",
        ));
    let s = Scenario::new()
        .permanent(P0, warded)
        .hand(P1, &[SHOCK])
        .graveyard(P1, &[MURDER, BEAR_CUB])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let ferox = s.find_on_battlefield_named(P0, "Ferox").unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(ferox)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let theirs = s.player(P1).graveyard.clone();
    let paid = pay(&s, P1, Some(evidence(theirs)));
    assert_eq!(paid.stack.len(), 1, "Shock is still there");
    let paid = resolve_top(&paid);
    assert_eq!(paid.object(ferox).unwrap().damage, 2);
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty(), "countered");
}

/// "You may collect evidence 10 rather than pay the mana cost for spells
/// you cast."
fn unraveler() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-unraveler"),
        "Unraveler",
        "{5}{U}{U}",
        &[],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::in_zone(FilterZone::Any),
        cost: ManaCost::default(),
        once_each_turn: false,
        casters: mtg_engine::ability::Who::You,
        x_is: None,
        other: vec![Cost::collect_evidence(10)],
        as_though_flash: false,
    }))
}

/// Rule 118.9: an alternative cost that isn't mana, from a static ability:
/// the spell is cast by collecting evidence 10 alone; that's collecting
/// evidence, but not the spell's optional additional cost (701.59c: "if
/// evidence was collected" stays false). The client is offered it with the
/// evidence to choose.
#[test]
fn collect_evidence_as_an_alternative_cost() {
    let s = Scenario::new()
        .permanent(P0, unraveler())
        .permanent(P0, monitor())
        .card_in_hand(P0, mask())
        .graveyard(P0, &[MURDER, MURDER, MURDER, BEAR_CUB])
        .build();
    let mask = s.find_in_hand_named(P0, "Mask").unwrap();
    let ids = s.player(P0).graveyard.clone();
    let allowed = |cards: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Allowed),
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::default()
    };
    assert!(queries::can_cast(&s, mask, false, None));
    let info = queries::cast_info(&s, mask, false).unwrap();
    let option = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Allowed)
        .unwrap();
    assert_eq!(option.cost, "Collect evidence 10");
    assert_eq!(
        option.costs[0].kind,
        queries::CostChoiceKind::CollectEvidence
    );
    assert_eq!(option.costs[0].mana_value, Some(10));
    assert_eq!(option.costs[0].values, vec![3, 3, 3, 2]);
    // 3 + 3 + 3 = 9 < 10.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, mask)
                .payment(allowed(ids[..3].to_vec()))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    // Not without the cards (and there's no mana).
    assert!(
        apply(
            &s,
            GameAction::cast(P0, mask).payment(allowed(vec![])).build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = act(&s, GameAction::cast(P0, mask).payment(allowed(ids)).build());
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.stack.len(), 2, "the spell and the evidence trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(
        s.player(P0).life,
        23,
        "2 from the trigger, 1 from the spell: its own cost wasn't paid"
    );
}

/// Rules 601.2c / 601.2f / 701.59a: "As an additional cost to cast this
/// spell, collect evidence X, where X is the total mana value of the
/// permanents this spell targets": X is computed with the chosen targets.
#[test]
fn collect_evidence_x_from_the_targets() {
    let necropsy = CardDefinition::instant(OracleId::new("test-necropsy"), "Necropsy", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::CollectEvidence(
            Amount::Aggregate {
                over: Objects::EachTarget,
                what: Aggregate::TotalManaValue,
            },
        )))
        .spell(
            vec![TargetSpec::creature().optional()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, necropsy)
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SHOCK, SHOCK, BEAR_CUB])
        .build();
    let necropsy = s.find_in_hand_named(P0, "Necropsy").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let shock = graveyard_card(&s, &SHOCK);
    let gy_bear = graveyard_card(&s, &BEAR_CUB);
    let casting = |targets: Vec<Target>, cards: Vec<ObjectId>| {
        GameAction::cast(P0, necropsy)
            .targets(targets)
            .payment(evidence(cards))
            .build()
    };
    // The bear's mana value is 2: one Shock is too little.
    assert!(
        apply(
            &s,
            casting(vec![Target::Object(bear)], vec![shock]),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let cast_ = act(&s, casting(vec![Target::Object(bear)], vec![gy_bear]));
    let done = resolve_top(&cast_);
    assert!(done.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // No target: collect evidence 0.
    let none = act(&s, casting(vec![Target::Unchosen], vec![]));
    assert_eq!(none.player(P0).graveyard.len(), 3);
}

/// "When this creature enters, you may collect evidence X. When you do,
/// you gain X life."
fn incinerator() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-incinerator"),
        "Incinerator",
        "{0}",
        &[],
        6,
        6,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![],
        Effect::may_collect_evidence_x(Effect::ReflexiveTrigger {
            targets: vec![],
            effect: Box::new(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            }),
        }),
    ))
}

/// Rules 107.3 / 701.59a / 603.12: "you may collect evidence X. When you
/// do, ... X ...": X is chosen (no more than the graveyard's total mana
/// value), then the cards; X = 0 still collects evidence.
#[test]
fn collect_evidence_x_chosen_as_it_resolves() {
    let base = || {
        let s = Scenario::new()
            .card_in_hand(P0, incinerator())
            .permanent(P0, monitor())
            .graveyard(P0, &[MURDER, BEAR_CUB])
            .build();
        let i = s.find_in_hand_named(P0, "Incinerator").unwrap();
        resolve_top(&resolve_top(
            &cast_from(&s, P0, i, vec![], Payment::default()).unwrap(),
        ))
    };
    let s = base();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Number { min, max, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a number, got {:?}", s.pending);
    };
    assert_eq!((*min, *max), (0, Some(5)));
    let s4 = option(&s, P0, 4);
    let murder = graveyard_card(&s4, &MURDER);
    let bear = graveyard_card(&s4, &BEAR_CUB);
    assert!(
        apply(
            &s4,
            GameAction::PayCost {
                player: P0,
                payment: Some(evidence(vec![murder])),
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "3 < 4"
    );
    let paid = pay(&s4, P0, Some(evidence(vec![murder, bear])));
    // The reflexive trigger and "whenever you collect evidence".
    let paid = resolve_top(&resolve_top(&paid));
    assert_eq!(paid.player(P0).life, 26);
    // X = 0: no cards, still collecting evidence.
    let zero = pay(&option(&s, P0, 0), P0, Some(evidence(vec![])));
    assert_eq!(zero.player(P0).graveyard.len(), 2);
    let zero = resolve_top(&resolve_top(&zero));
    assert_eq!(zero.player(P0).life, 22);
}

/// Rules 608.2d / 608.2h: the X chosen while the ability resolves is
/// known to the rest of it after its source is gone ("when this dies, you
/// may collect evidence X").
#[test]
fn collect_evidence_x_after_the_source_is_gone() {
    let mourner =
        CardDefinition::creature(OracleId::new("test-mourner"), "Mourner", "{0}", &[], 1, 1)
            .with_ability(Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::may_collect_evidence_x(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    }),
                }),
            ));
    let s = Scenario::new()
        .permanent(P0, mourner)
        .graveyard(P0, &[MURDER])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let m = s.find_on_battlefield_named(P0, "Mourner").unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(m)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 3);
    let murder = graveyard_card(&s, &MURDER);
    let s = resolve_top(&pay(&s, P0, Some(evidence(vec![murder]))));
    assert_eq!(s.player(P0).life, 23);
}

/// "Collect evidence 2: You gain 1 life." and "{0}: You may cast an
/// instant or sorcery spell from among cards exiled with this. If that
/// spell would be put into a graveyard, put it on the bottom of its
/// owner's library instead."
fn strider() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-strider"), "Strider", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::collect_evidence(2)],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::CastAnyNumber {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .exiled_with_source()
                            .with(Predicate::Type(vec![CardType::Instant, CardType::Sorcery])),
                    ),
                    free: false,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
                Effect::Continuous {
                    what: Objects::CastThisWay,
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(
                        StaticAbility::Replace {
                            event: ProposedEvent::PutIntoGraveyard {
                                what: ObjectFilter::spell().this(),
                            },
                            instead: Instead::PutOnBottomOfLibrary,
                        },
                    ))),
                    until_end_of_turn: false,
                },
            ]),
        ))
}

/// Rule 607.2a: the cards exiled to pay an activated ability's collect
/// evidence cost are exiled "with" its source, for its linked ability;
/// rules 608.2g / 400.7h / 614.1a: one is cast as another ability
/// resolves, and the rest of that ability finds the spell it became ("if
/// that spell would be put into a graveyard, put it on the bottom of its
/// owner's library instead").
#[test]
fn cards_exiled_to_collect_evidence_are_exiled_with_the_source() {
    let s = Scenario::new()
        .permanent(P0, strider())
        .graveyard(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let strider = s.find_on_battlefield_named(P0, "Strider").unwrap();
    let shock = graveyard_card(&s, &SHOCK);
    let bear = graveyard_card(&s, &BEAR_CUB);
    let s =
        resolve_top(&activate(&s, P0, strider, 0, vec![], evidence(vec![shock, bear])).unwrap());
    assert_eq!(s.object(strider).unwrap().exiled_with.len(), 2);
    let s = resolve_top(&activate(&s, P0, strider, 1, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a cast choice, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 1, "the instant, not the creature card");
    let exiled_shock = cards[0];
    let s = act(
        &s,
        GameAction::cast(P0, exiled_shock)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &SHOCK).is_some(), "on the bottom");
}

/// "When this creature dies, you may exile it and collect evidence 4. If
/// you do, return this card to the battlefield tapped."
fn phoenix() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-phoenix"),
        "Phoenix",
        "{1}{R}{R}",
        &[],
        3,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::this_dies(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::exile_and_collect_evidence(Objects::This, 4),
            then: Some(Box::new(Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            })),
            otherwise: None,
        },
    ))
}

/// Rules 118.12 / 701.59a / 400.7j: "exile it and collect evidence 4. If
/// you do, return this card": both costs together; the card itself can't be
/// evidence; the effect finds it in exile.
#[test]
fn exile_it_and_collect_evidence() {
    let s = Scenario::new()
        .permanent(P0, phoenix())
        .graveyard(P0, &[MURDER, SHOCK])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let bird = s.find_on_battlefield_named(P0, "Phoenix").unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bird)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::PayCost {
                collect_evidence,
                exile,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected a pay-cost decision, got {:?}", s.pending);
    };
    assert_eq!(*collect_evidence, Some(4));
    assert_eq!(exile.len(), 1);
    let dead = exile[0];
    let murder = graveyard_card(&s, &MURDER);
    let shock = graveyard_card(&s, &SHOCK);
    // The Phoenix (mana value 3) can't be its own evidence.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(evidence(vec![dead, shock])),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let back = pay(&s, P0, Some(evidence(vec![murder, shock])));
    let returned = back.find_on_battlefield_named(P0, "Phoenix").unwrap();
    assert!(back.object(returned).unwrap().tapped);
    assert!(back.player(P0).graveyard.is_empty());
    assert_eq!(back.exile.len(), 2);
}

/// Rules 118.12 / 701.59b: the cost can't be paid without enough mana value
/// in the graveyard apart from the card itself.
#[test]
fn exile_it_and_collect_evidence_needs_other_cards() {
    let s = Scenario::new()
        .permanent(P0, phoenix())
        .graveyard(P0, &[SHOCK])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let bird = s.find_on_battlefield_named(P0, "Phoenix").unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bird)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}
