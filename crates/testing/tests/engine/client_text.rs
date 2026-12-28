//! The text the engine hands to clients — a decision's description, the
//! log, target descriptions, error messages — reads as words for players,
//! never as Rust `Debug` output. `smoke_all_cards` and `queries_agreement`
//! check every card's text with the same guard (`common::unreadable`).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries;
use mtg_engine::state::{CreatedBy, DelayedAt, EffectOrigin, TriggersWhen};
use mtg_engine::*;

/// Fountainport Bell, resolved up to its "you may" choice.
fn bell_asks() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

/// A "you may" choice is described in the ability's own words: the clause
/// after "you may".
#[test]
fn optional_choice_is_described_by_the_oracle_text() {
    let s = bell_asks();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Optional { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the \"you may\" choice, got {:?}", s.pending);
    };
    let description = queries::pending_description(&s).unwrap().text;
    assert_eq!(
        description,
        "Search your library for a basic land card, reveal it, then shuffle and put that card on top."
    );
    assert_state_readable("Fountainport Bell", &s);
}

/// A "you may" choice of a spell, which has no ability text, is described
/// from its effect.
#[test]
fn optional_choice_of_an_effect_without_text_is_described_in_words() {
    let spell = CardDefinition::sorcery(OracleId::new("test-may-draw"), "Test Draw", "{0}").spell(
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::draw(1)),
        },
    );
    let s = Scenario::new()
        .library(P0, &[ISLAND, ISLAND])
        .card_in_hand(P0, spell)
        .build();
    let id = *s.player(P0).hand.last().unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment::from_pool())
            .build(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Optional { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the \"you may\" choice, got {:?}", s.pending);
    };
    let description = queries::pending_description(&s).unwrap().text;
    assert_eq!(description, "Draw a card");
}

/// Rejecting an action while a decision is pending names the decision in
/// words.
#[test]
fn decision_pending_error_reads_as_words() {
    let s = bell_asks();
    let err = apply(
        &s,
        GameAction::PassPriority { player: P0 },
        &ApplyFlags::NONE,
    )
    .unwrap_err()
    .to_string();
    assert_readable("decision pending", &err);
    assert!(err.contains("Search your library"), "{err}");
}

/// A trigger is logged with its text, not its trigger condition's
/// structure.
#[test]
fn trigger_log_line_shows_the_ability_text() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.log.iter().map(|l| l.render()).any(|l| l
            == "Fountainport Bell triggers: When this artifact enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top."),
        "{:#?}",
        s.log
    );
    assert_state_readable("Fountainport Bell trigger", &s);
}

/// Rule 708.2: a face-down spell resolving is logged as "a face-down
/// spell", not by its (empty) name.
#[test]
fn face_down_spell_resolving_is_named() {
    let s = Scenario::new()
        .hand(P0, &[AURELIAS_VINDICATOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &AURELIAS_VINDICATOR).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise).build(),
    ));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "a face-down spell resolves"),
        "{:#?}",
        s.log
    );
    assert_state_readable("face-down spell", &s);
}

/// "Up to X other target creatures and/or creature cards in graveyards"
/// reads as English: "other" before "target", the nouns in the plural.
#[test]
fn up_to_x_other_targets_read_as_english() {
    let vindicator = crate::cards::card(&AURELIAS_VINDICATOR).unwrap();
    let spec = vindicator
        .abilities
        .iter()
        .find_map(|a| match a {
            Ability::Triggered(t) if !t.targets.is_empty() => Some(t.targets[0].clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        mtg_engine::queries::describe::describe_spec(&spec, None),
        "up to X other target creatures and/or creature cards in graveyards"
    );
}

/// Target descriptions put "another" before "target" and keep qualifiers
/// after the noun, singular or plural.
#[test]
fn target_descriptions_read_as_english() {
    use mtg_engine::queries::describe::describe_spec;
    let one = TargetSpec::object(ObjectFilter::creature().other());
    assert_eq!(describe_spec(&one, None), "another target creature");
    let two = TargetSpec::object(ObjectFilter::creature().you_control()).up_to(Amount::Fixed(2));
    assert_eq!(
        describe_spec(&two, None),
        "up to 2 target creatures you control"
    );
    let sorceries =
        TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Sorcery))
            .up_to(Amount::Fixed(3));
    assert_eq!(
        describe_spec(&sorceries, None),
        "up to 3 target sorcery cards in graveyards"
    );
}

/// A filter's lists read "X or Y" (each list is "at least one of", rule
/// 105.2 for colors), its negations "non-", and the qualities a target
/// prompt must say for the player to find the target: "attached to a
/// permanent", "with mana value X", "exiled with" the source.
#[test]
fn target_descriptions_say_every_quality() {
    use mtg_engine::queries::describe::describe_spec;
    let target = |f: ObjectFilter| describe_spec(&TargetSpec::object(f), None);
    assert_eq!(
        target(
            ObjectFilter::permanent()
                .color(Color::Black)
                .color(Color::Red)
        ),
        "target black or red permanent"
    );
    assert_eq!(
        target(ObjectFilter::creature().not_color(Color::Black)),
        "target nonblack creature"
    );
    assert_eq!(
        target(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .not_subtype("Villain")
                .color(Color::Red)
                .color(Color::White)
                .you_control()
        ),
        "target legendary non-Villain red or white creature you control"
    );
    assert_eq!(
        target(ObjectFilter::creature().subtype("Elf").subtype("Warrior")),
        "target Elf or Warrior creature"
    );
    assert_eq!(
        target(
            ObjectFilter::permanent()
                .subtype("Aura")
                .attached_to_permanent()
        ),
        "target Aura attached to a permanent"
    );
    assert_eq!(
        target(
            ObjectFilter::card_in_graveyard()
                .subtype("Saga")
                .you_own()
                .mana_value_amount(Amount::X)
        ),
        "target Saga card in your graveyard with mana value X"
    );
    assert_eq!(
        target(
            ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .exiled_with_source()
        ),
        "target creature card exiled with this permanent"
    );
}

/// A filter built with `.except(..)` says what it leaves out: one quality
/// reads as "non-X" (Sunderflock's "non-Elemental creatures"), anything
/// more as "that isn't ...".
#[test]
fn target_descriptions_say_what_a_filter_excepts() {
    use mtg_engine::queries::describe::{describe_filter_plural, describe_spec};
    let target = |f: ObjectFilter| describe_spec(&TargetSpec::object(f), None);
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    assert_eq!(
        target(ObjectFilter::creature().except(ObjectFilter::creature().subtype("Elemental"))),
        "target non-Elemental creature"
    );
    assert_eq!(
        describe_filter_plural(
            &ObjectFilter::creature().except(ObjectFilter::creature().subtype("Elemental"))
        ),
        "non-Elemental creatures"
    );
    assert_eq!(
        target(
            ObjectFilter::permanent()
                .except(ObjectFilter::permanent().with_type(CardType::Land))
                .opponent_controls()
        ),
        "target nonland permanent an opponent controls"
    );
    assert_eq!(
        target(ObjectFilter::creature().except(ObjectFilter::permanent().you_control())),
        "target creature you don't control"
    );
    assert_eq!(
        target(
            ObjectFilter::permanent()
                .except(any().with_type(CardType::Land).supertype(Supertype::Basic))
        ),
        "target permanent that isn't a basic land"
    );
    assert_eq!(
        describe_filter_plural(
            &ObjectFilter::creature().except(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword(Keyword::Flying)
            )
        ),
        "creatures that aren't creatures you control with flying"
    );
    // Counters and names have words (Heartless Act, Ebondeath).
    assert_eq!(
        target(ObjectFilter::creature().except(ObjectFilter::permanent().with_any_counter())),
        "target creature with no counters on it"
    );
    assert_eq!(
        describe_filter_plural(
            &ObjectFilter::creature()
                .except(ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne))
        ),
        "creatures with no +1/+1 counters on them"
    );
    assert_eq!(
        target(ObjectFilter::permanent().except(any().named("Clever Conjurer"))),
        "target permanent not named Clever Conjurer"
    );
    assert_eq!(
        target(ObjectFilter::creature().except(ObjectFilter::creature().attacking())),
        "target creature that isn't an attacking creature"
    );
    // A quality with no words yet is never left out silently, nor said
    // as a bare noun ("creature that isn't a creature").
    assert_eq!(
        target(
            ObjectFilter::creature()
                .except(ObjectFilter::creature().with(Predicate::Is(Objects::named("chosen"))))
        ),
        "target creature (with exceptions)"
    );
}

/// Rule 702.1: a filter that asks for a keyword ability, or for its absence,
/// says so, whichever ability it is ("face-up creatures you control with
/// disguise"): a prompt never offers fewer objects than its words name.
#[test]
fn target_descriptions_name_the_keyword_ability_asked_for() {
    use mtg_engine::queries::describe::{describe_filter_plural, describe_spec};
    assert_eq!(
        describe_filter_plural(
            &ObjectFilter::creature()
                .you_control()
                .face_down(false)
                .with_keyword_ability(KeywordAbility::Disguise, true)
        ),
        "face-up creatures you control with disguise"
    );
    let target = |keyword, with| {
        describe_spec(
            &TargetSpec::object(ObjectFilter::creature().with_keyword_ability(keyword, with)),
            None,
        )
    };
    assert_eq!(
        target(KeywordAbility::Flanking, false),
        "target creature without flanking"
    );
    assert_eq!(
        target(KeywordAbility::LevelUp, true),
        "target creature with level up"
    );
    assert_eq!(
        target(KeywordAbility::CumulativeUpkeep, false),
        "target creature without cumulative upkeep"
    );
    assert_eq!(
        describe_filter_plural(
            &ObjectFilter::in_zone(FilterZone::Graveyard)
                .you_control()
                .with_keyword_ability(KeywordAbility::Flashback, true)
        ),
        "cards in your graveyard with flashback"
    );
}

/// The guard itself: Debug output is caught, words pass.
#[test]
fn the_guard_tells_debug_output_from_words() {
    for debug in [
        "Search { filter: ObjectFilter { zone: Library } }",
        "a decision is pending: DeclareAttackers { player: PlayerId(0) }",
        "Bear Cub triggers (On(EventFilter { kind: StepBegan }))",
        "Turn 1 (P0): PrecombatMain",
        " resolves",
        "target 0 (Object(ObjectId(3))) is illegal",
    ] {
        assert!(unreadable(debug).is_some(), "{debug}");
    }
    for words in [
        "Search your library for a basic land card, reveal it, then shuffle and put that card on top.",
        "{1}, Sacrifice this artifact: Draw a card.",
        "Bear Cub deals 2 damage to P1",
        "Turn 1 (P0): precombat main",
    ] {
        assert_eq!(unreadable(words), None, "{words}");
    }
}

/// A negated list of characteristics reads with "non" on each item, the
/// Oracle way ("noncreature, nonland permanent"), and "not any color" is
/// "colorless" (rule 105.2c: Ceremonious Rejection's "target colorless
/// spell").
#[test]
fn negated_characteristic_lists_say_non_for_each_item() {
    use mtg_engine::queries::describe::describe_spec;
    let target = |f: ObjectFilter| describe_spec(&TargetSpec::object(f), None);
    let all = vec![
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
    assert_eq!(
        target(ObjectFilter::spell().with(!Predicate::Color(all))),
        "target colorless spell"
    );
    assert_eq!(
        target(ObjectFilter::creature().with(!Predicate::Color(vec![Color::White, Color::Blue]))),
        "target nonwhite, nonblue creature"
    );
    assert_eq!(
        target(
            ObjectFilter::permanent()
                .with(!Predicate::Type(vec![CardType::Creature, CardType::Land]))
        ),
        "target noncreature, nonland permanent"
    );
    assert_eq!(
        target(ObjectFilter::creature().with(!Predicate::Subtype(vec![
            "Elf".to_string(),
            "Goblin".to_string()
        ]))),
        "target non-Elf, non-Goblin creature"
    );
    assert_eq!(
        target(ObjectFilter::creature().with(!Predicate::Supertype(vec![Supertype::Legendary]))),
        "target nonlegendary creature"
    );
}

/// Rule 608.2d: "choose odd or even. Creatures with mana value of that
/// quality can't block this turn": each option says which creatures.
#[test]
fn a_choice_between_restrictions_says_what_each_is_about() {
    let cant_block = |odd: u32| {
        Effect::restrict(
            Objects::Matching(ObjectFilter::creature().with(Predicate::ManaValueParity(odd))),
            Restriction::CantBlock,
        )
    };
    let twins = CardDefinition::sorcery(OracleId::new("test-twins"), "Test Twins", "{0}")
        .spell(vec![], Effect::ChoiceOf(vec![cant_block(1), cant_block(0)]));
    let s = Scenario::new().card_in_hand(P0, twins).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-twins"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(
        queries::choice_labels(&s),
        [
            "Creatures with odd mana value can't block until end of turn",
            "Creatures with even mana value can't block until end of turn"
        ]
    );
}

/// What a keyword does later says so while it waits and once it's on the
/// stack: dash (702.109a), warp (702.185a).
#[test]
fn what_a_keyword_does_at_the_end_step_is_in_words() {
    for (how, keyword, words) in [
        (
            AlternativeCost::Dash,
            Ability::Dash(ManaCost::parse("{R}").unwrap()),
            "return it to its owner's hand",
        ),
        (
            AlternativeCost::Warp,
            Ability::warp("{R}"),
            "exile it, and its owner may cast it from exile on a later turn",
        ),
    ] {
        let creature = CardDefinition::creature(
            OracleId::new("test-hasty"),
            "Hasty",
            "{3}{R}",
            &["Kavu"],
            3,
            3,
        )
        .with_ability(keyword);
        let s = Scenario::new()
            .battlefield(P0, &[MOUNTAIN])
            .card_in_hand(P0, creature)
            .build();
        let card = s.find_in_hand_named(P0, "Hasty").unwrap();
        let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let cast = cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(how),
                ..Payment::tap(&mountain)
            },
        )
        .unwrap();
        let s = resolve_top(&cast);
        let waiting: Vec<String> = queries::effects_view(&s, None)
            .into_iter()
            .map(|e| e.text)
            .collect();
        let later = format!("At the beginning of the next end step, {words}.");
        assert_eq!(waiting, [later]);
        assert_state_readable("waiting", &s);
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let on_stack = queries::stack_view(&s, None)[0].text.clone();
        assert_eq!(
            on_stack.map(|t| t.to_lowercase()),
            Some(words.to_lowercase())
        );
        assert_state_readable("on the stack", &s);
    }
}

/// What the catalog's message `key` says of `args`.
fn said(key: &str, args: Vec<(&str, i18n::Arg)>) -> String {
    i18n::Message::new(key, args).render()
}

/// "A" or "an" goes by how the word after it sounds.
#[test]
fn an_article_goes_by_the_sound_after_it() {
    for (token, words) in [
        ("Insect", "an Insect"),
        ("Unicorn", "a Unicorn"),
        ("Eldrazi Spawn", "an Eldrazi Spawn"),
        ("Goblin", "a Goblin"),
        ("Ooze", "an Ooze"),
    ] {
        let line = said(
            "log-creates-token",
            vec![
                ("player", "Ann".into()),
                ("token", token.into()),
                ("id", "#7".into()),
            ],
        );
        assert_eq!(line, format!("Ann creates {words} token (#7)"));
    }
    for (result, words) in [(1, "a 1"), (8, "an 8"), (11, "an 11"), (18, "an 18")] {
        let label = said("decision-label-reroll", vec![("result", result.into())]);
        assert_eq!(label, format!("Reroll {words}"));
    }
}

/// The log names the kind of token made, not its card ("Soldier Token").
#[test]
fn the_log_says_which_token_is_made() {
    let muster = CardDefinition::instant(OracleId::new("test-swarm"), "Swarm", "{0}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(CardDefinition::creature_token(
                "Insect",
                &[],
                &["Insect"],
                1,
                1,
            )),
            count: Amount::Fixed(1),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    );
    let s = Scenario::new().card_in_hand(P0, muster).build();
    let card = s.find_in_hand_named(P0, "Swarm").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let log: Vec<String> = s.log.iter().map(|m| m.render()).collect();
    assert!(
        log.iter().any(|l| l.contains(" creates an Insect token (")),
        "{log:?}"
    );
}

/// One of something isn't "1 cards" or "1 creature(s)".
#[test]
fn one_of_something_is_singular() {
    let one = |key: &str, arg: &str| said(key, vec![(arg, 1.into())]);
    assert_eq!(
        one("log-exiled-face-down", "count"),
        "a card is exiled face down"
    );
    assert_eq!(one("errors-choose-n-modes", "n"), "choose one mode");
    assert_eq!(
        one("errors-max-blocks", "max"),
        "it can block only one creature"
    );
    assert_eq!(
        one("errors-attack-unless-others", "count"),
        "it can't attack unless another such creature attacks"
    );
    assert_eq!(
        said(
            "errors-wrong-target-count",
            vec![("expected", 1.into()), ("got", 2.into())]
        ),
        "expected 1 target, got 2"
    );
}

/// Rules 702.16a / 702.11d: protection and hexproof name the quality
/// they're from.
#[test]
fn protection_and_hexproof_say_what_from() {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    for (from, words) in [
        (any().color(Color::Red), "red"),
        (any().with_type(CardType::Artifact), "artifacts"),
        (any().subtype("Dragon"), "Dragons"),
        (any(), "everything"),
    ] {
        assert_eq!(
            queries::describe::describe_ability(&Ability::ProtectionFrom(from.clone())),
            format!("Protection from {words}")
        );
        assert_eq!(
            queries::describe::describe_ability(&Ability::HexproofFrom(from)),
            format!("Hexproof from {words}")
        );
    }
}

/// An ability on the stack that's targeted goes by its source, as a target
/// and in the log.
#[test]
fn a_targeted_ability_is_named_by_its_source() {
    let healer = CardDefinition::artifact(OracleId::new("test-font"), "Font", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ),
    );
    let echo = CardDefinition::instant(OracleId::new("test-echo"), "Echo", "{0}").spell(
        vec![TargetSpec::stack_ability()],
        Effect::CopyAbility {
            target: Objects::Target(0),
        },
    );
    let s = Scenario::new()
        .permanent(P0, healer)
        .card_in_hand(P0, echo)
        .build();
    let font = s.find_on_battlefield_named(P0, "Font").unwrap();
    let s = activate(&s, P0, font, 0, vec![], Payment::default()).unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let card = s.find_in_hand_named(P0, "Echo").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(ability)],
        Payment::default(),
    )
    .unwrap();
    let echo = &queries::stack_view(&s, None)[1];
    assert_eq!(echo.targets[0].label, "Ability of Font");
}

/// Reminder text is read by itself where it follows a keyword on its line.
#[test]
fn a_created_ability_takes_whole_sentences_from_reminder_text() {
    let by = CreatedBy {
        when: TriggersWhen::Delayed(DelayedAt::NextEndStep),
        origin: EffectOrigin {
            source: ObjectId(1),
            name: "Digger".to_string(),
            oracle_id: None,
            text: Some(
                "Unearth {U} ({U}: Return this card from your graveyard to the battlefield. \
                 It gains haste. Exile it at the beginning of the next end step or if it would \
                 leave the battlefield. Unearth only as a sorcery.)"
                    .to_string(),
            ),
        },
    };
    assert_eq!(
        queries::created_ability_text(&by, false).as_deref(),
        Some(
            "Exile it at the beginning of the next end step or if it would leave the battlefield."
        )
    );
}

/// Rules 603.12 / 614.1a: "exile it instead. When you do, ..." is created by
/// the replacement effect, not by the spell that would have killed the
/// creature.
#[test]
fn a_replacement_effects_ability_is_its_own() {
    let dean = CardDefinition::enchantment(OracleId::new("test-dean"), "Dean", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature(),
            },
            instead: Instead::ExileWithSource(Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                }),
            }))),
        }),
    );
    let s = Scenario::new()
        .permanent(P0, dean)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let target = vec![Target::Object(cub)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, target, Payment::from_pool()));
    let by = s.stack[0].created_by.as_ref().unwrap();
    assert_eq!(by.origin.name, "Dean");
}

/// A refusal names what it's about, not by its id; a face-down permanent by
/// what it is (rule 708.2a).
#[test]
fn a_refusal_names_its_objects() {
    use mtg_engine::i18n::{Arg, Message};
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let refused = InvalidAction::IllegalAttacker {
        object: bear,
        reason: Message::new("errors-summoning-sickness", vec![]),
    };
    assert_eq!(
        refused.in_words(&s),
        "Bear Cub can't attack: summoning sickness"
    );
    let left = InvalidAction::IllegalAttacker {
        object: bear,
        reason: Message::new(
            "errors-attack-requirements",
            vec![
                (
                    "requirement",
                    Arg::from(Message::new("errors-attacks-if-able", vec![])),
                ),
                ("obeyed", Arg::from(0)),
                ("best", Arg::from(1)),
            ],
        ),
    };
    assert!(
        left.in_words(&s)
            .starts_with("Bear Cub: it attacks if able (rule 508.1d)")
    );
    let gone = InvalidAction::NoSuchObject(ObjectId(999));
    assert!(gone.in_words(&s).contains("#999"));
}
