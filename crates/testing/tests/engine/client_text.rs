//! The text the engine hands to clients — a decision's description, the
//! log, target descriptions, error messages — reads as words for players,
//! never as Rust `Debug` output. `smoke_all_cards` and `queries_agreement`
//! check every card's text with the same guard (`common::unreadable`).

use crate::cards::ids::*;
use crate::common::*;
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
