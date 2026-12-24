//! Abilities on the stack are objects that can be targeted and countered
//! (rules 113.2, 115.1d, 701.6a): Stifle.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn stifle_counters_a_triggered_ability() {
    // Fiend Hunter's enters ability is countered: nothing is exiled.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Blue, 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FIEND_HUNTER])
        .hand(P1, &[STIFLE])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let ability = s.stack[0]
        .ability_id
        .expect("an ability on the stack has an id");
    let legal = s.legal_targets(&TargetSpec::stack_ability(), P1, None);
    assert_eq!(legal, vec![Target::Object(ability)]);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &STIFLE,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &STIFLE).is_some());
}

/// Rule 701.6a: "counter all spells your opponents control and all
/// abilities your opponents control": each is removed from the stack (the
/// spell to its owner's graveyard), and `LastCount` is how many were
/// countered ("a token for each spell and ability countered this way").
#[test]
fn counter_all_spells_and_abilities_an_opponent_controls() {
    let answer = CardDefinition::instant(OracleId::new("test-answer"), "Test Answer", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::counter_all(
                Some(ObjectFilter::spell().opponent_controls()),
                Some(Who::Opponent),
            )
            .named("countered"),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(CardDefinition::creature_token(
                    "Faerie",
                    &[],
                    &["Faerie"],
                    1,
                    1,
                )),
                count: Amount::named("countered"),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FIEND_HUNTER, LIGHTNING_BOLT])
        .card_in_hand(P1, answer)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand_named(P1, "Test Answer").unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty(), "both countered");
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), "not exiled");
    let faeries = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.is_token)
        .count();
    assert_eq!(faeries, 2);
}

/// Rules 701.6a / 113.7a / 611.2b: "Counter up to one target activated or
/// triggered ability. If an ability of an artifact, creature, or
/// planeswalker is countered this way, that permanent loses all abilities
/// for as long as this creature remains on the battlefield" (Tishana's
/// Tidebinder): the ability's source, still on the battlefield; an
/// enchantment's ability countered this way changes nothing.
#[test]
fn the_source_of_an_ability_countered_this_way() {
    let binder = || {
        CardDefinition::creature(OracleId::new("test-binder"), "Binder", "{0}", &[], 3, 2)
            .with_keywords(&[Keyword::Flash])
            .with_ability(Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::stack_ability().optional()],
                Effect::seq(vec![
                    Effect::counter(0),
                    Effect::call("remembered", Objects::CounteredAbilitySources),
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::SourceRemainsOnBattlefield,
                        effect: Box::new(Effect::Continuous {
                            what: Objects::Matching(
                                ObjectFilter::permanent()
                                    .any_of(vec![
                                        ObjectFilter::permanent().with_type(CardType::Artifact),
                                        ObjectFilter::creature(),
                                        ObjectFilter::permanent().with_type(CardType::Planeswalker),
                                    ])
                                    .among(Objects::named("remembered")),
                            ),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                lose_all_abilities: true,
                                ..Default::default()
                            }),
                            until_end_of_turn: true,
                        }),
                    },
                ]),
            ))
    };
    let gain = || Ability::activated(vec![], vec![], Effect::gain_life(1));
    let pinger = CardDefinition::creature(OracleId::new("test-pinger"), "Pinger", "{1}", &[], 1, 1)
        .with_ability(gain());
    let shrine = CardDefinition::enchantment(OracleId::new("test-shrine"), "Shrine", "{1}")
        .with_ability(gain());
    let killer = CardDefinition::instant(OracleId::new("test-killer"), "Killer", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, pinger)
        .permanent(P0, shrine)
        .card_in_hand(P0, binder())
        .card_in_hand(P0, killer)
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let shrine = s.find_on_battlefield_named(P0, "Shrine").unwrap();
    let card = s.find_in_hand_named(P0, "Binder").unwrap();
    let counter_ability_of = |source: ObjectId| {
        let s = activate(&s, P0, source, 0, vec![], Payment::default()).unwrap();
        let ability = s.stack[0].ability_id.unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        let s = choose_targets(&s, P0, vec![Target::Object(ability)]);
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 0, "the ability was countered");
        assert_eq!(s.player(P0).life, 20);
        s
    };
    // A creature's ability: the creature loses all abilities.
    let s2 = counter_ability_of(pinger);
    assert!(s2.characteristics(pinger).unwrap().abilities.is_empty());
    assert!(!s2.characteristics(shrine).unwrap().abilities.is_empty());
    // For as long as the Binder remains on the battlefield.
    let binder = s2.find_on_battlefield_named(P0, "Binder").unwrap();
    let killer = s2.find_in_hand_named(P0, "Killer").unwrap();
    let s3 = resolve_top(
        &cast_from(
            &s2,
            P0,
            killer,
            vec![Target::Object(binder)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s3.find_on_battlefield_named(P0, "Binder").is_none());
    assert!(!s3.characteristics(pinger).unwrap().abilities.is_empty());
    // An enchantment's ability: nothing loses its abilities.
    let s4 = counter_ability_of(shrine);
    assert!(!s4.characteristics(shrine).unwrap().abilities.is_empty());
}

#[test]
fn stifle_cant_target_a_spell_or_a_permanent() {
    let s = Scenario::new()
        .mana(P1, ManaType::Blue, 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[STIFLE])
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &STIFLE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rules 113.8 / 608.2h: "its controller" of a targeted ability on the
/// stack is that ability's controller: "counter target ability. Its
/// controller draws a card" (after it's countered, as it last was) and
/// "counter target ability unless its controller pays {3}" (asked of that
/// player).
#[test]
fn the_controller_of_a_targeted_ability() {
    let instant = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![TargetSpec::stack_ability()], effect)
    };
    let draw = instant(
        "Test Quash",
        Effect::seq(vec![
            Effect::counter(0),
            Effect::DrawCards {
                player: PlayerRef::ControllerOfTarget(0),
                count: 1.into(),
            },
        ]),
    );
    let tax = instant(
        "Test Tax",
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{3}").unwrap(),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FIEND_HUNTER])
        .card_in_hand(P1, draw)
        .card_in_hand(P1, tax)
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let ability = s.stack[0].ability_id.unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let respond = |name: &str| {
        let card = s.find_in_hand_named(P1, name).unwrap();
        resolve_top(
            &cast_from(
                &s,
                P1,
                card,
                vec![Target::Object(ability)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let after = respond("Test Quash");
    assert!(after.stack.is_empty());
    assert_eq!(
        after.player(P0).hand.len(),
        1,
        "the ability's controller drew"
    );
    let after = respond("Test Tax");
    let Some(Decision::EffectChoice { player, .. }) = &after.pending else {
        panic!(
            "expected the ability's controller to be asked, got {:?}",
            after.pending
        );
    };
    assert_eq!(*player, P0);
    let declined = pay(&after, P0, None);
    assert!(declined.stack.is_empty(), "countered");
    assert!(declined.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Rules 118.12 / 101.4 / 701.6a: "For each spell and ability your
/// opponents control, counter it unless its controller pays {2}" (Whirlwind
/// Denial's shape): the controller decides for each, being told which one,
/// then the unpaid ones are countered together.
#[test]
fn counter_each_spell_and_ability_unless_its_controller_pays() {
    let denial = CardDefinition::instant(OracleId::new("test-denial"), "Test Denial", "{0}").spell(
        vec![],
        Effect::counter_all(
            Some(ObjectFilter::spell().opponent_controls()),
            Some(Who::Opponent),
        )
        .unless_pays(ResolutionCost::Mana {
            mana: ManaCost::parse("{2}").unwrap(),
            life: 0,
        }),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FIEND_HUNTER, LIGHTNING_BOLT])
        .card_in_hand(P1, denial)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand_named(P1, "Test Denial").unwrap();
    let mut s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    // Two questions, each naming its spell or ability: pay for the Bolt only.
    let mut asked = vec![];
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ) {
        let words = queries::pending_description(&s).unwrap();
        let detail = words.detail.clone().unwrap_or_default();
        asked.push(detail.clone());
        let payment = detail.contains("Lightning Bolt").then(Payment::from_pool);
        s = pay(&s, P0, payment);
    }
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(
        asked
            .iter()
            .any(|d| d.contains("the ability of Fiend Hunter")),
        "{asked:?}"
    );
    // The ability is countered, the Bolt stays and resolves.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), "not exiled");
}
