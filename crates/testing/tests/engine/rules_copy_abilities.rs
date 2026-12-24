//! Copying abilities on the stack (rules 707.10, 707.10b-c) and copying a
//! spell for each other target it could have (707.10d).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::effect::That;

use mtg_engine::*;

fn top_ability(s: &GameState) -> ObjectId {
    s.stack.last().unwrap().ability_id.expect("an ability")
}

/// Rules 707.10 / 707.10b: Strionic Resonator copies a triggered ability
/// (Thraben Inspector's investigate): two Clues.
#[test]
fn strionic_resonator_copies_a_triggered_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIONIC_RESONATOR])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let resonator = s.find_on_battlefield(P0, &STRIONIC_RESONATOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRABEN_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let trigger = top_ability(&s);
    let s = activate(
        &s,
        P0,
        resonator,
        0,
        vec![Target::Object(trigger)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let clues = s
        .permanents()
        .filter(|o| o.card.name == "Clue Token")
        .count();
    assert_eq!(clues, 2);
}

/// Strionic Resonator can't copy an activated ability.
#[test]
fn strionic_resonator_needs_a_triggered_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIONIC_RESONATOR])
        .hand(P0, &[LONELY_SANDBAR])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let resonator = s.find_on_battlefield(P0, &STRIONIC_RESONATOR).unwrap();
    let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let s = activate(&s, P0, sandbar, 2, vec![], Payment::from_pool()).unwrap();
    let cycling = top_ability(&s);
    let err = activate(
        &s,
        P0,
        resonator,
        0,
        vec![Target::Object(cycling)],
        Payment::from_pool(),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }), "{err}");
}

/// Rule 707.10: Lithoform Engine copies an activated ability (cycling),
/// so two cards are drawn.
#[test]
fn lithoform_engine_copies_an_activated_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[LITHOFORM_ENGINE])
        .hand(P0, &[LONELY_SANDBAR])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let s = activate(&s, P0, sandbar, 2, vec![], Payment::from_pool()).unwrap();
    let cycling = top_ability(&s);
    let s = activate(
        &s,
        P0,
        engine,
        0,
        vec![Target::Object(cycling)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy and the original");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rule 113.6g: an activated ability that says "this ability can't be
/// copied" works on the stack: an effect copying it creates no copy.
#[test]
fn an_ability_that_cant_be_copied_isnt_copied() {
    let totem = CardDefinition::artifact(OracleId::new("test-totem"), "Test Totem", "{0}")
        .with_ability(
            Ability::activated(vec![], vec![], Effect::gain_life(1))
                .with_text("Gain 1 life. This ability can't be copied.")
                .cant_be_copied(),
        );
    let s = Scenario::new()
        .battlefield(P0, &[LITHOFORM_ENGINE])
        .permanent(P0, totem)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let totem = s.find_on_battlefield_named(P0, "Test Totem").unwrap();
    let s = activate(&s, P0, totem, 0, vec![], Payment::default()).unwrap();
    let ability = top_ability(&s);
    let s = activate(
        &s,
        P0,
        engine,
        0,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "only the original");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 707.10d: Radiate copies Lightning Bolt for each other permanent
/// or player it could target.
#[test]
fn radiate_copies_for_each_other_target() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, RADIATE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let bolt = s.stack.last().unwrap().source_object();
    let s = cast(
        &s,
        P0,
        &RADIATE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        4,
        "the Bolt and copies for the Lions and both players"
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Rules 707.10 / 608.2h: "whenever you cast an instant spell, copy that
/// spell" copies the spell as it last existed on the stack even when it
/// was countered in response.
#[test]
fn a_spell_countered_in_response_is_still_copied() {
    let echo = CardDefinition::enchantment(OracleId::new("Echo"), "Echo", "{0}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_type(&[CardType::Instant]),
            ),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        ),
    );
    let gain = CardDefinition::instant(OracleId::new("Gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, echo)
        .card_in_hand(P0, gain)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Gain").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21, "the copy resolved");
}

/// Rules 113.7a / 702.34a (channel): an ability whose cost discarded its
/// source still has that source, as it last existed (an enchantment card in
/// the hand, now in the graveyard: 400.7j), so "copy target ability ... from
/// an enchantment source" (Weaver of Harmony) can target it, and the copy
/// gains the life too.
#[test]
fn an_ability_whose_cost_discarded_its_source_keeps_that_source() {
    let channeler = CardDefinition::creature(
        OracleId::new("test-channeler"),
        "Test Channeler",
        "{2}{G}",
        &["Spirit"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::activated(
        vec![Cost::DiscardThis],
        vec![],
        Effect::gain_life(3),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[WEAVER_OF_HARMONY])
        .card_in_hand(P0, channeler)
        .mana(P0, ManaType::Green, 1)
        .build();
    let weaver = s.find_on_battlefield(P0, &WEAVER_OF_HARMONY).unwrap();
    let card = s.player(P0).hand[0];
    let s = activate(&s, P0, card, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).graveyard.len(), 1, "discarded as the cost");
    let on_stack = top_ability(&s);
    let copy = ability_index(&s, weaver, "Copy target");
    let mut s = activate(
        &s,
        P0,
        weaver,
        copy,
        vec![Target::Object(on_stack)],
        Payment::from_pool(),
    )
    .expect("an ability from an enchantment source");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 26, "the copy and the original");
}

/// Rules 707.10 / 608.2h (Repeated Reverberation's ruling: copies are
/// created even if the spell or ability that caused the trigger has been
/// countered by the time it resolves): "copy that ability" copies a
/// loyalty ability countered in response, as it last was on the stack.
#[test]
fn a_countered_ability_is_still_copied() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Jace",
        3,
    )
    .with_ability(
        Ability::loyalty(1, vec![], Effect::gain_life(1)).with_text("+1: You gain 1 life."),
    );
    let quash = CardDefinition::instant(OracleId::new("test-quash"), "Test Quash", "{0}")
        .spell(vec![TargetSpec::stack_ability()], Effect::counter(0));
    let s = Scenario::new()
        .permanent(P0, walker)
        .card_in_hand(P0, quash)
        .hand(P0, &[REPEATED_REVERBERATION])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPEATED_REVERBERATION,
        vec![],
        Payment::from_pool(),
    ));
    let walker = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let s = activate(&s, P0, walker, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and the delayed trigger");
    let ability = s.stack[0].ability_id.unwrap();
    let quash = s.find_in_hand_named(P0, "Test Quash").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            quash,
            vec![Target::Object(ability)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "the ability was countered");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "two copies");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 707.10d / 707.10c: "whenever a player casts an instant or sorcery
/// spell that targets only this creature, that player copies that spell
/// for each other creature they control that the spell could target": the
/// caster (here the opponent of the trigger's controller) copies it, for
/// their own other creatures only, and controls the copies.
#[test]
fn rule_707_10d_copies_for_each_other_creature_the_caster_controls() {
    let mirror = CardDefinition::creature(
        OracleId::new("test-mirror"),
        "Test Mirror",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .targets_only(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::copy_spell_for_each_other_target(Objects::Triggering)
                .among(ObjectFilter::creature().with(Predicate::Controller(
                    ControllerFilter::ControllerOf(That::Triggering),
                )))
                .copied_by(PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever a player casts an instant or sorcery spell that targets only this creature, that player copies that spell for each other creature they control that the spell could target. Each copy targets a different one of those creatures."),
    );
    let s = Scenario::new()
        .permanent(P1, mirror)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mirror = s.find_on_battlefield_named(P1, "Test Mirror").unwrap();
    // P1 controls the Mirror, and P0's spell targets it: P0 copies the
    // spell for P0's own creatures.
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(mirror)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3, "the spell and copies for Cub and Lions");
    for entry in &s.stack[1..] {
        assert_eq!(entry.controller, P0, "the caster controls the copies");
    }
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(cub), Some(5));
    assert_eq!(s.power(lions), Some(5));
    assert_eq!(s.power(bears), Some(2), "not the caster's creature");
}

/// "Choose target spell or ability that targets only a single permanent or
/// player. Copy that spell or ability for each other permanent or player the
/// spell or ability could target."
fn radiator() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-radiator"), "Test Radiator", "{0}").spell(
        vec![TargetSpec::spell_or_ability_that_targets_only_one()],
        Effect::copy_spell_for_each_other_target(0),
    )
}

/// "Test Ping deals 1 damage to target creature and 1 damage to any target."
fn double_ping() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-ping"), "Test Ping", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
    )
}

/// Rules 707.10d / 115.9c: a spell with two targets that are the same
/// creature targets only a single permanent; each copy targets another
/// object or player with both, and there's none for a player, who can't be
/// the first target. One with two different targets can't be chosen.
#[test]
fn rule_707_10d_every_target_of_each_copy_is_the_same() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAVER_OF_HARMONY])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .card_in_hand(P0, double_ping())
        .card_in_hand(P0, radiator())
        .build();
    let weaver = Target::Object(s.find_on_battlefield(P0, &WEAVER_OF_HARMONY).unwrap());
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let ping = s.find_in_hand_named(P0, "Test Ping").unwrap();
    let radiator = s.find_in_hand_named(P0, "Test Radiator").unwrap();
    let radiate = |s: &GameState| {
        let spell = Target::Object(s.stack[0].source_object());
        cast_from(s, P0, radiator, vec![spell], Payment::default())
    };
    let two = cast_from(&s, P0, ping, vec![weaver, bears], Payment::default()).unwrap();
    assert!(radiate(&two).is_err(), "it targets two creatures");

    let s = cast_from(&s, P0, ping, vec![weaver, weaver], Payment::default()).unwrap();
    let s = resolve_top(&radiate(&s).unwrap());
    assert_eq!(s.stack.len(), 2, "the original and a copy for the Bears");
    assert_eq!(s.stack[1].targets, vec![bears, bears]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Rule 707.10d: the same of an activated ability: a copy for each other
/// creature and player it could target, controlled by who copies it. An
/// ability with no target can't be chosen.
#[test]
fn rule_707_10d_copies_an_ability_for_each_other_target() {
    let pinger = CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        ))
        .with_ability(Ability::activated(vec![], vec![], Effect::gain_life(1)));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, pinger)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WEAVER_OF_HARMONY])
        .card_in_hand(P0, radiator())
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    let radiate = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        let radiator = s.find_in_hand_named(P0, "Test Radiator").unwrap();
        let ability = Target::Object(top_ability(&s));
        cast_from(&s, P0, radiator, vec![ability], Payment::default())
    };
    let gain = activate(&s, P1, pinger, 1, vec![], Payment::default()).unwrap();
    assert!(radiate(&gain).is_err(), "it has no target");

    let at = vec![Target::Player(P0)];
    let s = activate(&s, P1, pinger, 0, at, Payment::default()).unwrap();
    let mut s = resolve_top(&radiate(&s).unwrap());
    assert_eq!(s.stack.len(), 4, "for P1, the Bears and the Weaver");
    assert!(s.stack[1..].iter().all(|e| e.controller == P0));
    assert!(s.stack[1..].iter().all(|e| e.trigger_batch.is_some()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    for (player, id) in [(P0, &GRIZZLY_BEARS), (P1, &WEAVER_OF_HARMONY)] {
        let creature = s.find_on_battlefield(player, id).unwrap();
        assert_eq!(s.object(creature).unwrap().damage, 1);
    }
}

/// "If you would copy a spell one or more times, instead copy it that many
/// times plus an additional time. You may choose new targets for the
/// additional copy."
fn staff() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-staff"), "Test Staff", "{3}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::SpellCopied { by: Who::You },
            instead: Instead::plus(1),
        }),
    )
}

/// "Whenever you cast an instant spell, [copy it]."
fn copier(copy: Effect) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-copier"), "Test Copier", "{0}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_type(&[CardType::Instant]),
            ),
            vec![],
            copy,
        ),
    )
}

/// P0 casts Lightning Bolt at P1's Bear Cub and the copying trigger starts
/// to resolve.
fn bolt_copied(copy: Effect, staffs: usize, opposing: usize) -> GameState {
    let mut s = Scenario::new()
        .permanent(P0, copier(copy))
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1);
    for _ in 0..staffs {
        s = s.permanent(P0, staff());
    }
    for _ in 0..opposing {
        s = s.permanent(P1, staff());
    }
    let s = s.build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// How many copies there are once every one asking for new targets has kept
/// its own.
fn copies_kept(mut s: GameState) -> (usize, usize) {
    let mut asked = 0;
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::NewTargets { current, .. },
    }) = s.pending.clone()
    {
        asked += 1;
        s = choose_targets(&s, player, current);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    (s.stack.len() - 1, asked)
}

/// Rules 614.1a / 614.5 / 707.10: each such effect adds one copy to the whole
/// instruction, however many copies it makes; only for the player who
/// copies, and only when there's at least one copy.
#[test]
fn rule_614_1a_a_spell_copied_an_additional_time() {
    let copy = || Effect::copy_spell(Objects::Triggering);
    assert_eq!(copies_kept(bolt_copied(copy(), 0, 1)), (1, 1), "not theirs");
    assert_eq!(copies_kept(bolt_copied(copy(), 1, 0)), (2, 2));
    assert_eq!(copies_kept(bolt_copied(copy(), 2, 0)), (3, 3));
    assert_eq!(copies_kept(bolt_copied(copy().times(3), 1, 0)), (4, 4));
    assert_eq!(copies_kept(bolt_copied(copy().times(0), 1, 0)), (0, 0));
}

/// Rules 614.1a / 707.10c: new targets may be chosen for the additional copy
/// even when none can be for the original one; copies with different targets
/// may be ordered by their controller (707.10d).
#[test]
fn rule_614_1a_new_targets_only_for_the_additional_copy() {
    let s = bolt_copied(Effect::copy_spell_same_targets(Objects::Triggering), 1, 0);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(copies_kept(s.clone()), (2, 1), "one of them asks");
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    assert!(s.pending.is_none());
    let targets: Vec<Vec<Target>> = s.stack[1..].iter().map(|e| e.targets.clone()).collect();
    assert_eq!(targets.len(), 2);
    assert!(targets.contains(&vec![Target::Object(cub)]));
    assert!(targets.contains(&vec![Target::Object(lions)]));
    let batches: Vec<Option<u32>> = s.stack[1..].iter().map(|e| e.trigger_batch).collect();
    assert!(batches[0].is_some() && batches[0] == batches[1]);
}

/// Rules 614.1a / 707.10d: "copy that spell for each other creature it could
/// target" copies it that many times plus one, with the original's target
/// until a new one is chosen; with no such creature, not at all.
#[test]
fn rule_614_1a_an_additional_copy_to_those_for_each_other_target() {
    let each = || {
        Effect::copy_spell_for_each_other_target(Objects::Triggering)
            .among(ObjectFilter::creature())
    };
    let s = bolt_copied(each(), 1, 0);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 3);
    let targets: Vec<Vec<Target>> = s.stack.iter().map(|e| e.targets.clone()).collect();
    assert!(targets.contains(&vec![Target::Object(cub)]), "the original");
    assert!(targets.contains(&vec![Target::Object(lions)]));
    assert!(
        targets.contains(&vec![Target::Player(P1)]),
        "the additional"
    );
    let none = Effect::copy_spell_for_each_other_target(Objects::Triggering)
        .among(ObjectFilter::creature().you_control());
    assert_eq!(copies_kept(bolt_copied(none, 1, 0)), (0, 0));
}

/// Rules 614.1a / 707.10c: each player copying a spell adds their own.
#[test]
fn rule_614_1a_the_player_who_copies_adds_the_copy() {
    let by = |copier| Effect::CopySpellBy {
        spell: Objects::Triggering,
        copier,
    };
    let s = bolt_copied(by(PlayerRef::EachPlayer), 0, 1);
    assert_eq!(copies_kept(s.clone()), (3, 3));
    let mut s = s;
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::NewTargets { current, .. },
    }) = s.pending.clone()
    {
        s = choose_targets(&s, player, current);
    }
    let theirs = s.stack.iter().filter(|e| e.controller == P1).count();
    assert_eq!(theirs, 2, "P1's Staff");
}

/// "Whenever [this] becomes the target of an ability that targets only it,
/// copy that ability for each other creature you control that ability could
/// target. Each copy targets a different one of those creatures."
fn eternal_soldier() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-eternal"),
        "Test Eternal",
        "{2}{R}{W}",
        &["Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::TargetsOnlyIt)
                    .with(EventPredicate::TargetedByAbility(true)),
            ),
            vec![],
            Effect::copy_ability_for_each_other_target(Objects::Triggering)
                .among(ObjectFilter::creature().you_control().other()),
        )
        .with_text("Whenever Test Eternal becomes the target of an ability that targets only it, copy that ability for each other creature you control that ability could target. Each copy targets a different one of those creatures."),
    )
}

/// An artifact with "{0}: [effect]".
fn trainer(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}")
        .with_ability(Ability::activated(vec![], targets, effect).with_text("Train."))
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Rules 115.9c / 707.10d (Agrus Kos's rulings): an ability that targets
/// only the creature, whoever controls it, is copied for each other
/// creature its controller controls that the ability could target; the
/// copies are theirs, a batch they may order, above the original.
#[test]
fn rule_707_10d_copies_an_ability_for_each_other_creature_it_could_target() {
    let not_a_cat = || TargetSpec::object(ObjectFilter::creature().not_subtype("Cat"));
    let s = Scenario::new()
        .permanent(P0, eternal_soldier())
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(
            P0,
            trainer("Drum", vec![not_a_cat()], Effect::pump(0, 1, 1)),
        )
        .permanent(
            P1,
            trainer("Horn", vec![not_a_cat()], Effect::pump(0, 1, 1)),
        )
        .build();
    let on = |p, id: &OracleId| s.find_on_battlefield(p, id).unwrap();
    let kos = s.find_on_battlefield_named(P0, "Test Eternal").unwrap();
    let (cub, bears) = (on(P0, &BEAR_CUB), on(P0, &GRIZZLY_BEARS));
    let (lions, giant) = (on(P0, &SAVANNAH_LIONS), on(P1, &HILL_GIANT));
    for (player, name) in [(P0, "Drum"), (P1, "Horn")] {
        let s = if player == P1 {
            act(&s, GameAction::pass(P0))
        } else {
            s.clone()
        };
        let source = s.find_on_battlefield_named(player, name).unwrap();
        let s = activate(
            &s,
            player,
            source,
            0,
            vec![Target::Object(kos)],
            Payment::default(),
        )
        .unwrap();
        let original = s.stack[0].ability_id;
        assert_eq!(s.stack.len(), 2, "it triggered");
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 3, "two copies");
        assert_eq!(s.stack[0].ability_id, original, "the original is below");
        let targets: Vec<Target> = s.stack[1..].iter().map(|e| e.targets[0]).collect();
        assert!(targets.contains(&Target::Object(cub)) && targets.contains(&Target::Object(bears)));
        for copy in &s.stack[1..] {
            assert_eq!(copy.controller, P0, "the trigger's controller");
            assert_eq!(copy.source_object(), source);
            assert!(copy.trigger_batch.is_some(), "in the order they choose");
        }
        let s = resolve_all(&s);
        let power = |id| s.power(id).unwrap();
        assert_eq!([power(kos), power(cub), power(bears)], [4, 3, 3]);
        assert_eq!([power(lions), power(giant)], [2, 3], "no copy for them");
    }
}

/// Rule 608.2h: an ability countered before the trigger resolves is copied
/// as it last existed on the stack; rule 113.6g: one that can't be copied
/// isn't.
#[test]
fn rule_608_2h_copies_an_ability_that_was_countered() {
    let stop = CardDefinition::instant(OracleId::new("test-stop"), "Test Stop", "{0}")
        .spell(vec![TargetSpec::stack_ability()], Effect::counter(0));
    let once = CardDefinition::artifact(OracleId::new("test-once"), "Once", "{0}").with_ability(
        Ability::activated(vec![], vec![TargetSpec::creature()], Effect::pump(0, 1, 1))
            .with_text("Train. This ability can't be copied.")
            .cant_be_copied(),
    );
    let s = Scenario::new()
        .permanent(P0, eternal_soldier())
        .battlefield(P0, &[BEAR_CUB])
        .permanent(
            P0,
            trainer("Drum", vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
        )
        .permanent(P0, once)
        .card_in_hand(P0, stop)
        .build();
    let named = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let kos = named("Test Eternal");
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let use_on_kos = |source: ObjectId| {
        let on = vec![Target::Object(kos)];
        activate(&s, P0, source, 0, on, Payment::default()).unwrap()
    };
    let used = use_on_kos(named("Drum"));
    let drummed = used.stack[0].ability_id.unwrap();
    let card = used.find_in_hand_named(P0, "Test Stop").unwrap();
    let countered = cast_from(
        &used,
        P0,
        card,
        vec![Target::Object(drummed)],
        Payment::from_pool(),
    )
    .unwrap();
    let after = resolve_all(&countered);
    assert_eq!((after.power(kos), after.power(cub)), (Some(3), Some(3)));
    let after = resolve_all(&use_on_kos(named("Once")));
    assert_eq!((after.power(kos), after.power(cub)), (Some(4), Some(2)));
}

/// Rule 115.9c: an ability with several targets, all of them the creature,
/// targets only it: it triggers once, and each copy has one creature for
/// all its targets; 707.10d: only one that's legal for each of them. An
/// ability that also targets something else, or a spell, doesn't trigger
/// it.
#[test]
fn rule_115_9c_an_ability_with_all_its_targets_the_same_creature() {
    let s = Scenario::new()
        .permanent(P0, eternal_soldier())
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .permanent(
            P0,
            trainer(
                "Drum",
                vec![
                    TargetSpec::object(ObjectFilter::creature()),
                    TargetSpec::object(ObjectFilter::creature().max_power(3).min_power(2))
                        .separate_word(),
                ],
                Effect::seq(vec![Effect::pump(0, 1, 0), Effect::pump(1, 0, 1)]),
            ),
        )
        .permanent(P0, test_weakling())
        .build();
    let named = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let (kos, drum, weakling) = (named("Test Eternal"), named("Drum"), named("Test Weakling"));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let use_on = |a: ObjectId, b: ObjectId| {
        activate(
            &s,
            P0,
            drum,
            0,
            vec![Target::Object(a), Target::Object(b)],
            Payment::default(),
        )
        .unwrap()
    };
    let both = use_on(kos, kos);
    assert_eq!(both.stack.len(), 2, "one trigger");
    let both = resolve_top(&both);
    assert_eq!(both.stack.len(), 3, "the Cub and the Lions");
    for copy in &both.stack[1..] {
        assert_eq!(copy.targets.len(), 2);
        assert_eq!(copy.targets[0], copy.targets[1]);
        assert_ne!(copy.targets[0], Target::Object(weakling), "power 1");
    }
    let both = resolve_all(&both);
    assert_eq!((both.power(cub), both.toughness(cub)), (Some(3), Some(3)));
    assert_eq!(use_on(kos, cub).stack.len(), 1, "it targets the Cub too");
    assert_eq!(use_on(cub, kos).stack.len(), 1, "it targets the Cub too");
    let grown = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(kos)],
        Payment::from_pool(),
    );
    assert_eq!(grown.stack.len(), 1, "a spell isn't an ability");
}

fn test_weakling() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-weakling"),
        "Test Weakling",
        "{0}",
        &["Rat"],
        1,
        1,
    )
}

/// Rule 707.10d (Zada's ruling): a spell with several targets, all of them
/// the same creature, is copied for each other creature that's a legal
/// target for all of them.
#[test]
fn rule_707_10d_copies_a_spell_whose_targets_are_all_the_same() {
    let zada = CardDefinition::creature(
        OracleId::new("test-grinder"),
        "Test Grinder",
        "{0}",
        &["Goblin"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().targets_only(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::copy_spell_for_each_other_target(Objects::Triggering)
                .among(ObjectFilter::creature().you_control()),
        )
        .with_text("Whenever you cast a spell that targets only this creature, copy that spell for each other creature you control that the spell could target."),
    );
    let warp = CardDefinition::instant(OracleId::new("test-warp"), "Test Warp", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::creature().min_power(2)).separate_word(),
        ],
        Effect::seq(vec![Effect::pump(0, 1, 0), Effect::pump(1, 0, 1)]),
    );
    let s = Scenario::new()
        .permanent(P0, zada)
        .permanent(P0, test_weakling())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, warp)
        .build();
    let zada = s.find_on_battlefield_named(P0, "Test Grinder").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Warp").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(zada), Target::Object(zada)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "a copy for the Cub, not the 1/1");
    assert_eq!(s.stack[1].targets, vec![Target::Object(cub); 2]);
    let s = resolve_all(&s);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert_eq!((s.power(zada), s.toughness(zada)), (Some(4), Some(4)));
}

/// Rules 608.2h / 707.10d / 707.10e: a spell countered in response is copied
/// all the same, as it last existed on the stack: for each other creature it
/// could target, and which creatures "that spell could target" are.
#[test]
fn copies_for_other_targets_of_a_spell_that_left_the_stack() {
    let that_spell = || Objects::Triggering;
    let each = Effect::copy_spell_for_each_other_target(that_spell())
        .among(ObjectFilter::creature().you_control());
    let one = Effect::seq(vec![
        Effect::choose_objects(
            PlayerRef::Controller,
            ObjectFilter::creature().other().could_be_targeted_by(
                ObjectFilter::in_zone(FilterZone::Stack).with(Predicate::Is(that_spell())),
            ),
            1,
        )
        .named("chosen"),
        Effect::copy_spell_targeting(that_spell(), Objects::named("chosen")),
    ]);
    for effect in [each, one] {
        let zada = CardDefinition::creature(
            OracleId::new("test-zada"),
            "Test Zada",
            "{0}",
            &["Goblin"],
            3,
            3,
        )
        .with_ability(Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().targets_only(ObjectFilter::attached_self()),
            ),
            vec![],
            effect,
        ));
        let s = Scenario::new()
            .permanent(P0, zada)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[GIANT_GROWTH])
            .mana(P0, ManaType::Green, 1)
            .hand(P1, &[COUNTERSPELL])
            .mana(P1, ManaType::Blue, 2)
            .build();
        let zada = s.find_on_battlefield_named(P0, "Test Zada").unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(zada)],
            Payment::from_pool(),
        );
        let growth = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = resolve_top(&cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![Target::Object(growth)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
        let mut s = resolve_top(&s);
        if s.pending.is_some() {
            s = choose(&s, P0, vec![bears]);
        }
        let s = resolve_stack(&s);
        assert_eq!((pt(&s, bears), pt(&s, zada)), ((5, 5), (3, 3)));
    }
}

/// Rules 707.10 / 113.3b-c: "copy all other activated and triggered
/// abilities you control": each on the stack, not the one resolving, not
/// another player's, and not the copies it makes.
#[test]
fn every_other_ability_you_control_is_copied() {
    let gainer = |n| {
        CardDefinition::artifact(OracleId::new("test-gainer"), "Gainer", "{0}")
            .with_ability(Ability::activated(vec![], vec![], Effect::gain_life(n)))
    };
    let echo = CardDefinition::artifact(OracleId::new("test-echoer"), "Echoer", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::ForEachObject {
                what: Objects::OnStack {
                    spells: None,
                    abilities: Some(Who::You),
                },
                effect: Box::new(Effect::CopyAbility {
                    target: Objects::Affected,
                }),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, gainer(1))
        .permanent(P0, echo)
        .permanent(P1, gainer(5))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Gainer").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Gainer").unwrap();
    let echo = s.find_on_battlefield_named(P0, "Echoer").unwrap();
    let bolt = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool());
    let s = activate(&s, P0, mine, 0, vec![], Payment::default()).unwrap();
    let s = activate(&s, P0, mine, 0, vec![], Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, theirs, 0, vec![], Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, echo, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 4 + 2, "two copies, of yours only");
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 22));
}

/// Rule 115.7d: "you may choose new targets for any number of other spells
/// and/or abilities": each on the stack is offered, a player's own spells
/// and an opponent's ability included; keeping its targets changes nothing.
#[test]
fn new_targets_for_any_number_of_spells_and_abilities() {
    let pinger =
        CardDefinition::artifact(OracleId::new("test-pinger"), "Pinger", "{0}").with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(2, 0)),
        );
    let bender = CardDefinition::instant(OracleId::new("test-bender"), "Bender", "{0}").spell(
        vec![],
        Effect::ForEachObject {
            what: Objects::OnStack {
                spells: Some(ObjectFilter::spell()),
                abilities: Some(Who::Any),
            },
            effect: Box::new(Effect::ChangeAnyTargetsOfTarget {
                target: Objects::Affected,
            }),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, pinger)
        .card_in_hand(P0, bender)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Pinger").unwrap();
    let at_me = || vec![Target::Player(P0)];
    let s = cast(&s, P1, &LIGHTNING_BOLT, at_me(), Payment::from_pool());
    let s = activate(&s, P1, pinger, 0, at_me(), Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let bender = s.find_in_hand_named(P0, "Bender").unwrap();
    let s = cast_from(&s, P0, bender, vec![], Payment::default()).unwrap();
    // The ability, on top, is asked about first; then the spell, kept.
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, at_me());
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 18));
}

/// Rules 602.1a / 605.3b / 707.10: an activated mana ability with {X} in
/// its activation cost is an ability activated with {X} in it: "copy that
/// ability" puts a copy of it onto the stack, with the same X, though it
/// never was there itself, and the copy adds its mana as it resolves. An
/// ability that says nothing of {X} is about abilities that aren't mana
/// abilities, or asks for them.
#[test]
fn a_mana_ability_with_x_in_its_cost_is_copied_onto_the_stack() {
    let copier = CardDefinition::enchantment(OracleId::new("test-copier"), "Copier", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::XInCost)
                    .with(EventPredicate::IncludingManaAbilities),
            ),
            vec![],
            Effect::CopyAbility {
                target: Objects::TriggeringOther,
            },
        ));
    let rockets = CardDefinition::artifact(OracleId::new("test-rockets"), "Rockets", "{1}")
        .with_ability(Ability::mana_ability(
            vec![
                Cost::Mana(ManaCost::parse("{X}").unwrap()),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red, ManaType::Blue],
                count: Amount::X,
            }),
        ));
    let s = Scenario::new()
        .permanent(P0, copier)
        .permanent(P0, rockets)
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = s.find_on_battlefield_named(P0, "Rockets").unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, id, 0)
            .x(2)
            .mana_choice(ManaType::Red)
            .payment(Payment::from_pool())
            .build(),
    );
    let pool = |s: &GameState| {
        let pool = &s.player(P0).mana_pool;
        (pool.get(ManaType::Red), pool.get(ManaType::Blue))
    };
    assert_eq!(pool(&s), (2, 0), "it resolved at once");
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the copy");
    assert_eq!(pool(&s), (2, 0));
    let s = resolve_top(&s);
    // Its mana is chosen anew as it resolves (608.2d).
    let s = option(&s, P0, 1);
    assert_eq!(pool(&s), (2, 2));
    assert!(s.stack.is_empty());
}
