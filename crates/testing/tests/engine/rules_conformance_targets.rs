//! Rules-conformance suite for modes and targets (rules 700.2, 115,
//! 601.2b-d, 608.2b-c, and hexproof 702.11, shroud 702.18, protection
//! 702.16 and ward 702.21 as they bear on targeting), written from the
//! Comprehensive Rules text with test cards built here: which modes can be
//! chosen and how their targets line up, what can be a target and how many
//! times, changing targets, copies keeping modes and divisions, and what a
//! spell does when some or all of its targets became illegal. Behaviour
//! already tested elsewhere (`rules_modes`, `rules_targets`,
//! `rules_targeting_restrictions`, `rules_conformance_lookback`'s 608.2b
//! section, `rules_keywords`' ward) isn't repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::ContinuousEffectKind;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-targets-{name}"))
}

/// A vanilla creature costing {0}.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", &["Beast"], power, toughness)
}

/// An instant costing `cost`: `targets`, `effect`.
fn instant_costing(
    name: &str,
    cost: &str,
    targets: Vec<TargetSpec>,
    effect: Effect,
) -> CardDefinition {
    CardDefinition::instant(id(name), name, cost).spell(targets, effect)
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    instant_costing(name, "{0}", targets, effect)
}

/// A free modal instant: "Choose `n` —" the modes.
fn modal(
    name: &str,
    n: u32,
    repeatable: bool,
    modes: Vec<(Vec<TargetSpec>, Effect)>,
) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}").modal_choose(n, repeatable, modes)
}

/// "Target creature you control gains `keyword` until end of turn."
fn grant(name: &str, keyword: Keyword) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::gain_keyword(Objects::Target(0), keyword),
    )
}

/// "Destroy target creature. You gain 3 life."
fn smite() -> CardDefinition {
    instant(
        "Smite",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}

/// "Target player loses `n` life."
fn lose(player: usize, n: i32) -> Effect {
    Effect::LoseLife {
        player: PlayerRef::Target(player),
        amount: Amount::Fixed(n),
    }
}

/// "Target player gains `n` life."
fn gain(player: usize, n: i32) -> Effect {
    Effect::GainLife {
        player: PlayerRef::Target(player),
        amount: Amount::Fixed(n),
    }
}

fn bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn hand(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"))
}

fn try_cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    cast_from(
        s,
        player,
        hand(s, player, name),
        targets,
        Payment::from_pool(),
    )
}

fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    try_cast_named(s, player, name, targets).unwrap_or_else(|e| panic!("{e}"))
}

/// Casts a "choose one" spell with this mode.
fn try_cast_mode(
    s: &GameState,
    name: &str,
    mode: usize,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, hand(s, P0, name))
            .mode(mode)
            .targets(targets)
            .build(),
        &ApplyFlags::NONE,
    )
}

fn try_cast_modes(
    s: &GameState,
    name: &str,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, hand(s, P0, name))
            .modes(modes)
            .targets(targets)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// The player with priority passes it (to the other player, with the stack
/// unchanged).
fn pass(s: &GameState) -> GameState {
    act(
        s,
        GameAction::pass(s.priority.expect("somebody has priority")),
    )
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn damage(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).expect("on the battlefield").damage
}

// ----- 700.2: modes ---------------------------------------------------------

/// "Choose one — • Destroy target artifact. • You gain 3 life."
fn shatter_or_heal() -> CardDefinition {
    modal(
        "Shatter or Heal",
        1,
        false,
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (vec![], Effect::gain_life(3)),
        ],
    )
}

/// Rules 700.2a / 700.2c / 601.2c: a mode whose target can't be chosen (no
/// artifact anywhere) can't be chosen; the other mode is cast as though the
/// spell had no targets, and it does what that mode says.
#[test]
fn a_mode_with_no_legal_target_cant_be_chosen() {
    let s = Scenario::new().card_in_hand(P0, shatter_or_heal()).build();
    assert!(try_cast_mode(&s, "Shatter or Heal", 0, vec![]).is_err());
    let s = try_cast_mode(&s, "Shatter or Heal", 1, vec![]).unwrap();
    assert!(s.stack[0].targets.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 700.2a / 601.2c: a modal spell none of whose modes can be chosen
/// (each needs a target that doesn't exist) can't be cast.
#[test]
fn a_modal_spell_with_no_legal_mode_cant_be_cast() {
    let card = modal(
        "Two Breaks",
        1,
        false,
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ],
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .permanent(P1, creature("Bear", 2, 2))
        .build();
    let card = hand(&s, P0, "Two Breaks");
    assert!(!queries::can_cast(&s, card, false, None));
    let bear = bf(&s, P1, "Bear");
    for mode in [0, 1] {
        assert!(try_cast_mode(&s, "Two Breaks", mode, vec![]).is_err());
        assert!(try_cast_mode(&s, "Two Breaks", mode, vec![Target::Object(bear)]).is_err());
    }
}

/// "When this creature enters, choose one — • Destroy target artifact. •
/// It deals 2 damage to target creature an opponent controls."
fn modal_enterer() -> CardDefinition {
    creature("Enterer", 1, 1).with_ability(Ability::triggered_modal(
        Trigger::this_enters(),
        None,
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls(),
                )],
                Effect::damage(2, 0),
            ),
        ],
        false,
    ))
}

/// Rule 700.2b: a modal triggered ability chooses its mode as it's put on
/// the stack, among the modes that can be chosen; when none can (no
/// artifact, no opponent's creature), it's removed from the stack.
#[test]
fn a_modal_trigger_with_no_legal_mode_is_removed() {
    let s = Scenario::new().card_in_hand(P0, modal_enterer()).build();
    let s = resolve_top(&cast_named(&s, P0, "Enterer", vec![]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.stack.is_empty(), "the trigger was removed");

    let s = Scenario::new()
        .card_in_hand(P0, modal_enterer())
        .permanent(P1, creature("Bear", 2, 2))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Enterer", vec![]));
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => {
            assert_eq!(available, &vec![1], "only the mode with a legal target")
        }
        other => panic!("expected a mode choice, got {other:?}"),
    }
}

/// "Choose three. You may choose the same mode more than once. • It deals
/// 1 damage to target creature. • You gain 1 life."
fn triple_ping() -> CardDefinition {
    modal(
        "Triple Ping",
        3,
        true,
        vec![
            (vec![TargetSpec::creature()], Effect::damage(1, 0)),
            (vec![], Effect::gain_life(1)),
        ],
    )
}

/// Rule 700.2d: a mode chosen several times is treated as that mode
/// appearing that many times in sequence; its target may be the same
/// object each time, or different ones.
#[test]
fn a_repeated_mode_may_choose_the_same_target_each_time() {
    let s = Scenario::new()
        .card_in_hand(P0, triple_ping())
        .permanent(P1, creature("Ox", 3, 3))
        .permanent(P1, creature("Elk", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let elk = bf(&s, P1, "Elk");
    let same = try_cast_modes(
        &s,
        "Triple Ping",
        vec![0, 0, 0],
        vec![Target::Object(ox), Target::Object(ox), Target::Object(ox)],
    )
    .unwrap();
    let same = resolve_top(&same);
    assert!(same.object(ox).is_none(), "three damage to the Ox");

    let split = try_cast_modes(
        &s,
        "Triple Ping",
        vec![0, 0, 1],
        vec![Target::Object(ox), Target::Object(elk)],
    )
    .unwrap();
    let split = resolve_top(&split);
    assert_eq!(damage(&split, ox), 1);
    assert_eq!(damage(&split, elk), 1);
    assert_eq!(split.player(P0).life, 21);
}

/// "Choose one or more — • Target player loses 1 life. • It deals 2
/// damage to target creature and 2 damage to target player. • Target
/// player gains 5 life."
fn three_ways() -> CardDefinition {
    modal(
        "Three Ways",
        3,
        false,
        vec![
            (vec![TargetSpec::player()], lose(0, 1)),
            (
                vec![TargetSpec::creature(), TargetSpec::player()],
                Effect::seq(vec![
                    Effect::damage(2, 0),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(1),
                        amount: Amount::Fixed(2),
                    },
                ]),
            ),
            (vec![TargetSpec::player()], gain(0, 5)),
        ],
    )
    .choosing_at_least(1)
}

/// Rules 700.2d / 601.2c: with several modes chosen, each mode's targets
/// are its own, in the order of the modes: a mode's "target player" is the
/// player chosen for that mode, whichever modes come before it and however
/// many targets they have, and the last mode's targets are all there.
#[test]
fn each_chosen_modes_targets_are_its_own() {
    let s = Scenario::new()
        .card_in_hand(P0, three_ways())
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let all = try_cast_modes(
        &s,
        "Three Ways",
        vec![0, 1, 2],
        vec![
            Target::Player(P1),
            Target::Object(ox),
            Target::Player(P1),
            Target::Player(P0),
        ],
    )
    .unwrap();
    let all = resolve_top(&all);
    assert_eq!(all.player(P1).life, 17, "1 life lost and 2 damage");
    assert_eq!(all.player(P0).life, 25);
    assert_eq!(damage(&all, ox), 2);

    let last_two = try_cast_modes(
        &s,
        "Three Ways",
        vec![1, 2],
        vec![Target::Object(ox), Target::Player(P0), Target::Player(P1)],
    )
    .unwrap();
    let last_two = resolve_top(&last_two);
    assert_eq!(last_two.player(P0).life, 18);
    assert_eq!(last_two.player(P1).life, 25);
    assert_eq!(damage(&last_two, ox), 2);

    assert!(
        try_cast_modes(
            &s,
            "Three Ways",
            vec![1, 2],
            vec![Target::Object(ox), Target::Player(P0)],
        )
        .is_err(),
        "the last mode's target is missing"
    );
}

/// Rules 700.2g / 707.10: a copy of a modal spell copies the mode chosen
/// for it; the copy's controller may choose new targets, but not another
/// mode.
#[test]
fn a_copy_of_a_modal_spell_keeps_its_mode() {
    let card = modal(
        "Bolt or Balm",
        1,
        false,
        vec![
            (vec![TargetSpec::player()], lose(0, 3)),
            (vec![], Effect::gain_life(4)),
        ],
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .card_in_hand(
            P0,
            instant("Echo", vec![TargetSpec::spell()], Effect::copy_spell(0)),
        )
        .build();
    let s = try_cast_mode(&s, "Bolt or Balm", 0, vec![Target::Player(P1)]).unwrap();
    let spell = s.stack[0].source_object();
    let s = cast_named(&s, P0, "Echo", vec![Target::Object(spell)]);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(
        s.stack[1].mode, s.stack[0].mode,
        "the copy's mode is the original's"
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 17, "the copy lost its new target 3 life");
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 700.2a: an activated ability's mode is chosen as it's activated,
/// and a mode whose target can't be chosen can't be.
#[test]
fn an_activated_abilitys_mode_needs_its_targets() {
    let rod = CardDefinition::artifact(id("Rod"), "Rod", "{0}").with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                SpellMode::new(vec![], Effect::gain_life(2)),
            ],
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::seq(vec![]))
        })
        .with_text("{T}: Choose one —"),
    );
    let s = Scenario::new().permanent(P0, rod).build();
    let rod = bf(&s, P0, "Rod");
    let with_mode = |mode: usize| {
        apply(
            &s,
            GameAction::activate(P0, rod, 0).mode(mode).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_mode(0).is_err(), "no enchantment to target");
    let s = resolve_top(&with_mode(1).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

// ----- 115: targets ---------------------------------------------------------

/// Rule 115.2: "target creature" means a creature permanent: a creature
/// spell on the stack and a creature card in a hand aren't legal targets.
#[test]
fn only_permanents_are_legal_targets() {
    let s = Scenario::new()
        .card_in_hand(P0, creature("Ox", 3, 3))
        .card_in_hand(P0, creature("Elk", 3, 3))
        .card_in_hand(P0, smite())
        .build();
    let elk = hand(&s, P0, "Elk");
    assert!(try_cast_named(&s, P0, "Smite", vec![Target::Object(elk)]).is_err());
    let s = cast_named(&s, P0, "Ox", vec![]);
    let ox_spell = s.stack[0].source_object();
    assert!(try_cast_named(&s, P0, "Smite", vec![Target::Object(ox_spell)]).is_err());
}

/// Rule 115.4: "any target" is a creature, player, planeswalker or battle;
/// a noncreature artifact or a spell can't be chosen.
#[test]
fn any_target_is_a_creature_player_planeswalker_or_battle() {
    let zap = || instant("Zap", vec![TargetSpec::any_target()], Effect::damage(1, 0));
    let s = Scenario::new()
        .card_in_hand(P0, zap())
        .card_in_hand(P0, smite())
        .permanent(P1, creature("Ox", 3, 3))
        .permanent(P1, test_jace())
        .permanent(
            P1,
            CardDefinition::artifact(id("Trinket"), "Trinket", "{0}"),
        )
        .build();
    let ox = bf(&s, P1, "Ox");
    let jace = bf(&s, P1, "Test Jace");
    let trinket = bf(&s, P1, "Trinket");
    for ok in [
        Target::Object(ox),
        Target::Object(jace),
        Target::Player(P1),
        Target::Player(P0),
    ] {
        assert!(try_cast_named(&s, P0, "Zap", vec![ok]).is_ok(), "{ok:?}");
    }
    assert!(try_cast_named(&s, P0, "Zap", vec![Target::Object(trinket)]).is_err());
    let s = cast_named(&s, P0, "Smite", vec![Target::Object(ox)]);
    let spell = s.stack[0].source_object();
    assert!(try_cast_named(&s, P0, "Zap", vec![Target::Object(spell)]).is_err());
}

/// Rule 115.5: an ability on the stack is an illegal target for itself:
/// "whenever you cast a spell, counter target activated or triggered
/// ability" with no other ability on the stack has no legal target, so it's
/// removed (603.3d).
#[test]
fn an_ability_on_the_stack_cant_target_itself() {
    let watcher = CardDefinition::enchantment(id("Watcher"), "Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![TargetSpec::stack_ability()],
            Effect::counter(0),
        )
        .with_text("Whenever you cast a spell, counter target activated or triggered ability."),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, instant("Spark", vec![], Effect::gain_life(1)))
        .build();
    let s = cast_named(&s, P0, "Spark", vec![]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(
        s.stack.len(),
        1,
        "only the spell: the trigger had no legal target"
    );
}

/// Rules 115.3 / 601.2c: one instance of "target" ("two target
/// creatures") can't choose the same creature twice; two instances
/// ("target creature ... target creature") can.
#[test]
fn one_target_word_cant_choose_the_same_object_twice() {
    let ping_each = |targets| Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, targets)]);
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Two Pings",
                vec![TargetSpec::creature(), TargetSpec::creature()],
                ping_each(1),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Ping and Ping",
                vec![
                    TargetSpec::creature(),
                    TargetSpec::creature().separate_word(),
                ],
                ping_each(1),
            ),
        )
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let twice = vec![Target::Object(ox), Target::Object(ox)];
    assert!(try_cast_named(&s, P0, "Two Pings", twice.clone()).is_err());
    let s = resolve_top(&cast_named(&s, P0, "Ping and Ping", twice));
    assert_eq!(damage(&s, ox), 2, "dealt damage once for each instance");
}

/// Rules 115.6 / 608.2b: "up to one target creature" with no target chosen
/// isn't targeted, so it resolves (gaining the life); with a target chosen
/// that became illegal, every target is illegal and it doesn't resolve.
#[test]
fn an_up_to_spell_with_no_targets_chosen_still_resolves() {
    let card = instant(
        "Maybe Shrink",
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![Effect::pump(0, -2, -2), Effect::gain_life(2)]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let none = resolve_top(&cast_named(&s, P0, "Maybe Shrink", vec![]));
    assert_eq!(none.player(P0).life, 22);

    let ox = bf(&s, P1, "Ox");
    let s = pass(&cast_named(
        &s,
        P0,
        "Maybe Shrink",
        vec![Target::Object(ox)],
    ));
    let s = resolve_top(&cast_named(&s, P1, "Cloak", vec![Target::Object(ox)]));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "the spell didn't resolve");
    assert_eq!(s.power(ox), Some(3));
}

/// "Change any targets of target spell" (rule 115.7c).
fn sidestep() -> CardDefinition {
    instant(
        "Sidestep",
        vec![TargetSpec::spell()],
        Effect::ChangeAnyTargetsOfTarget {
            target: Objects::Target(0),
        },
    )
}

/// Rules 115.7a / 115.7c: a target can be changed only to another legal
/// target: a creature with hexproof, controlled by the spell's
/// controller's opponent, isn't one.
#[test]
fn a_target_cant_be_changed_to_an_illegal_one() {
    let s = Scenario::new()
        .card_in_hand(P0, smite())
        .card_in_hand(P0, sidestep())
        .permanent(P1, creature("Ox", 3, 3))
        .permanent(
            P1,
            creature("Wisp", 1, 1).with_keywords(&[Keyword::Hexproof]),
        )
        .permanent(P1, creature("Elk", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let wisp = bf(&s, P1, "Wisp");
    let elk = bf(&s, P1, "Elk");
    let s = cast_named(&s, P0, "Smite", vec![Target::Object(ox)]);
    let spell = s.stack[0].source_object();
    let s = resolve_top(&cast_named(&s, P0, "Sidestep", vec![Target::Object(spell)]));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wisp)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "hexproof: not a legal target for the spell"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elk)]));
    assert!(s.object(elk).is_none() && s.object(ox).is_some());
}

/// "It deals 4 damage divided as you choose among one or two targets."
fn split_bolt() -> CardDefinition {
    instant(
        "Split Bolt",
        vec![TargetSpec::any_target().divided_among_at_most(4, 2)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

/// Rule 115.7f: when new targets are chosen for a copy of a spell that
/// divides its damage, the original division can't be changed: 3 and 1
/// stays 3 and 1, whatever the targets become.
#[test]
fn new_targets_keep_the_division() {
    let s = Scenario::new()
        .card_in_hand(P0, split_bolt())
        .card_in_hand(
            P0,
            instant("Echo", vec![TargetSpec::spell()], Effect::copy_spell(0)),
        )
        .permanent(P1, creature("Ox", 5, 5))
        .permanent(P1, creature("Elk", 5, 5))
        .build();
    let ox = bf(&s, P1, "Ox");
    let elk = bf(&s, P1, "Elk");
    let s = cast_named(
        &s,
        P0,
        "Split Bolt",
        vec![
            Target::Object(ox),
            Target::Object(ox),
            Target::Object(ox),
            Target::Player(P1),
        ],
    );
    let spell = s.stack[0].source_object();
    let s = resolve_top(&cast_named(&s, P0, "Echo", vec![Target::Object(spell)]));
    let two_and_two = vec![
        Target::Object(elk),
        Target::Object(elk),
        Target::Player(P1),
        Target::Player(P1),
    ];
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: two_and_two,
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the division can't change"
    );
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(elk),
            Target::Object(elk),
            Target::Object(elk),
            Target::Player(P0),
        ],
    );
    let s = resolve_all(&s);
    assert_eq!(damage(&s, elk), 3);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(damage(&s, ox), 3);
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 115.9a: "a spell with a single target" counts each time an object
/// was chosen as a target: a spell that chose the same creature for two
/// instances of "target" has two targets.
#[test]
fn a_spell_targeting_one_object_twice_hasnt_a_single_target() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            instant(
                "Ping and Ping",
                vec![
                    TargetSpec::creature(),
                    TargetSpec::creature().separate_word(),
                ],
                Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
            ),
        )
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let s = cast_named(
        &s,
        P0,
        "Ping and Ping",
        vec![Target::Object(ox), Target::Object(ox)],
    );
    let spell = s.stack[0].source_object();
    let spec = TargetSpec::spell_or_ability_with_single_target();
    assert!(
        !s.legal_targets(&spec, P0, None)
            .contains(&Target::Object(spell))
    );
}

/// Rule 115.9a: "spell or ability with one or more targets" looks at the
/// targets chosen, any number and kind of them, whatever became of them
/// since; a spell with no targets, or that could have had some and has
/// none, isn't one.
#[test]
fn a_spell_or_ability_with_one_or_more_targets() {
    let up_to_two = || {
        instant(
            "Up to Two",
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
    };
    let rod = |name: &str, targets: Vec<TargetSpec>| {
        CardDefinition::artifact(OracleId::new(name), name, "{0}").with_ability(
            Ability::activated(vec![], targets, Effect::gain_life(1))
                .with_text("{0}: You gain 1 life."),
        )
    };
    let start = || {
        Scenario::new()
            .card_in_hand(P0, up_to_two())
            .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(3)))
            .permanent(P0, rod("Aimed", vec![TargetSpec::player()]))
            .permanent(P0, rod("Unaimed", vec![]))
            .permanent(P1, creature("Ox", 3, 3))
            .permanent(P1, creature("Elk", 3, 3))
            .build()
    };
    let spec = TargetSpec::spell_or_ability_with_targets();
    let offered = |s: &GameState| s.legal_targets(&spec, P0, None).len();

    let s = start();
    let (ox, elk) = (bf(&s, P1, "Ox"), bf(&s, P1, "Elk"));
    for (targets, is_one) in [
        (vec![], false),
        (vec![Target::Object(ox)], true),
        (vec![Target::Object(ox), Target::Object(elk)], true),
    ] {
        let s = cast_named(&s, P0, "Up to Two", targets);
        assert_eq!(offered(&s), usize::from(is_one));
    }
    assert_eq!(offered(&cast_named(&s, P0, "Balm", vec![])), 0);
    for (name, targets, is_one) in [
        ("Aimed", vec![Target::Player(P1)], true),
        ("Unaimed", vec![], false),
    ] {
        let source = bf(&s, P0, name);
        let s = activate(&s, P0, source, 0, targets, Payment::default()).unwrap();
        assert_eq!(offered(&s), usize::from(is_one), "{name}");
    }

    // Its target is gone: still a spell with a target.
    let mut s = cast_named(&s, P0, "Up to Two", vec![Target::Object(ox)]);
    s.object_mut(ox).unwrap().damage = 3;
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield_named(P1, "Ox").is_none());
    assert_eq!(offered(&s), 1);
}

/// Rules 115.10 / 115.10a: "each creature" affects creatures it doesn't
/// target: hexproof and shroud don't stop it, and a ward creature's ward
/// doesn't trigger, since it didn't become a target.
#[test]
fn objects_a_spell_affects_without_targeting_arent_its_targets() {
    let sweep = instant(
        "Sweep",
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, sweep)
        .permanent(
            P1,
            creature("Wisp", 1, 1).with_keywords(&[Keyword::Hexproof]),
        )
        .permanent(P1, creature("Veil", 1, 1).with_keywords(&[Keyword::Shroud]))
        .permanent(
            P1,
            creature("Warden", 2, 2).with_ability(Ability::ward("{3}", 0)),
        )
        .build();
    let s = cast_named(&s, P0, "Sweep", vec![]);
    assert_eq!(s.stack.len(), 1, "ward didn't trigger");
    let s = resolve_top(&s);
    for name in ["Wisp", "Veil", "Warden"] {
        assert!(s.find_in_graveyard_named(P1, name).is_some(), "{name} died");
    }
}

/// Rule 115.10b: "you" in a spell's text isn't a target: a player with
/// shroud (True Believer) still gains life from their own "you gain 3
/// life".
#[test]
fn you_isnt_a_target() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUE_BELIEVER])
        .card_in_hand(P0, instant("Balm", vec![], Effect::gain_life(3)))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Balm", vec![]));
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 115.1b: an Aura spell targets the object it will enchant, and a
/// target that became illegal (shroud) makes it not resolve; an Aura
/// permanent targets nothing, so the creature it enchants gaining shroud
/// doesn't make it fall off.
#[test]
fn an_aura_spell_targets_but_an_aura_permanent_doesnt() {
    let aura = || {
        CardDefinition::aura(id("Weight"), "Weight", "{0}", ObjectFilter::creature())
            .with_ability(Ability::anthem(ObjectFilter::attached(), -1, 0))
    };
    let s = Scenario::new()
        .card_in_hand(P0, aura())
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");

    let attached = resolve_top(&cast_named(&s, P0, "Weight", vec![Target::Object(ox)]));
    let weight = bf(&attached, P0, "Weight");
    let attached = pass(&attached);
    let attached = resolve_top(&cast_named(
        &attached,
        P1,
        "Cloak",
        vec![Target::Object(ox)],
    ));
    assert_eq!(attached.object(weight).unwrap().attached_to, Some(ox));
    assert_eq!(attached.power(ox), Some(2));

    let s = pass(&cast_named(&s, P0, "Weight", vec![Target::Object(ox)]));
    let s = resolve_top(&cast_named(&s, P1, "Cloak", vec![Target::Object(ox)]));
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard_named(P0, "Weight").is_some(),
        "the Aura spell didn't resolve"
    );
}

// ----- 608.2b: targets checked on resolution --------------------------------

/// "Destroy target creature. It deals 1 damage to each creature. Target
/// player gains 2 life."
fn smash_and_sweep() -> CardDefinition {
    instant(
        "Smash and Sweep",
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(1),
            },
            gain(1, 2),
        ]),
    )
}

/// Rules 608.2b / 702.11b: a creature that gained hexproof in response is
/// an illegal target of its opponent's spell; the spell still resolves for
/// its legal target, the illegal one isn't affected by the part that
/// targets it (not destroyed), but an untargeted part still affects it
/// (1 damage).
#[test]
fn an_illegal_target_is_still_affected_by_untargeted_parts() {
    let s = Scenario::new()
        .card_in_hand(P0, smash_and_sweep())
        .card_in_hand(P1, grant("Veil", Keyword::Hexproof))
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let s = pass(&cast_named(
        &s,
        P0,
        "Smash and Sweep",
        vec![Target::Object(ox), Target::Player(P0)],
    ));
    let s = resolve_top(&cast_named(&s, P1, "Veil", vec![Target::Object(ox)]));
    let s = resolve_top(&s);
    assert!(s.object(ox).is_some(), "not destroyed");
    assert_eq!(damage(&s, ox), 1, "the untargeted damage still hit it");
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 608.2b: "if part of the effect requires information about an
/// illegal target, it fails to determine any such information": "target
/// player gains life equal to target creature's power, and that creature's
/// controller loses 2 life" with the creature illegal (shroud) does
/// neither, though the player is still a legal target.
#[test]
fn information_about_an_illegal_target_isnt_determined() {
    let card = instant(
        "Measure",
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            Effect::LoseLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Fixed(2),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let legal = resolve_top(&cast_named(
        &s,
        P0,
        "Measure",
        vec![Target::Object(ox), Target::Player(P0)],
    ));
    assert_eq!(legal.player(P0).life, 23);
    assert_eq!(legal.player(P1).life, 18);

    let s = pass(&cast_named(
        &s,
        P0,
        "Measure",
        vec![Target::Object(ox), Target::Player(P0)],
    ));
    let s = resolve_top(&cast_named(&s, P1, "Cloak", vec![Target::Object(ox)]));
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).life,
        20,
        "the power of an illegal target isn't known"
    );
    assert_eq!(s.player(P1).life, 20, "nor its controller");
}

/// Rule 608.2b: an illegal target isn't affected by the part of the
/// effect it's illegal for, but a part that only names it, neither acting
/// on it nor reading its information, still refers to it (Feral Contest's
/// ruling: "If just the first targeted creature is an illegal target ...
/// the second targeted creature is still affected by the blocking
/// restriction"): "put a +1/+1 counter on target creature you control;
/// another target creature blocks it this turn if able" with the first
/// creature given shroud in response: no counter, but the second creature
/// must still block it.
#[test]
fn rule_608_2b_a_part_that_only_names_an_illegal_target_still_refers_to_it() {
    let card = instant(
        "Contest",
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().different_from_target(0),
        ],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::must_block(Objects::Target(1), Objects::TargetAsChosen(0)),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .card_in_hand(P0, grant("Cloak", Keyword::Shroud))
        .permanent(P0, creature("Bear", 2, 2))
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let bear = bf(&s, P0, "Bear");
    let ox = bf(&s, P1, "Ox");
    let s = cast_named(
        &s,
        P0,
        "Contest",
        vec![Target::Object(bear), Target::Object(ox)],
    );
    let s = resolve_top(&cast_named(&s, P0, "Cloak", vec![Target::Object(bear)]));
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        None,
        "the illegal target isn't affected"
    );
    // What the effect says of the Ox (`Effect::rule_about`).
    let holder = s.continuous_effects.iter().find_map(|e| match e.kind {
        ContinuousEffectKind::PlayerAbilities { holder } if e.affected == [ox] => s.object(holder),
        _ => None,
    });
    assert!(
        holder.unwrap().card.abilities.iter().any(|a| matches!(
            a,
            Ability::Static(StaticAbility::Restriction {
                restriction: Restriction::BlocksEachIfAble(which),
                ..
            }) if which.all.contains(&Predicate::ObjectIn(vec![bear]))
        )),
        "the legal target must still block the illegal one"
    );
}

// ----- 702.11 hexproof, 702.18 shroud, 702.16 protection, 702.21 ward --------

/// Rule 702.11b: hexproof stops the spells and abilities of its
/// controller's opponents, not its controller's own.
#[test]
fn hexproof_stops_only_opponents_spells_and_abilities() {
    let pinger = creature("Pinger", 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: It deals 1 damage to target creature."),
    );
    let s = Scenario::new()
        .permanent(P0, pinger.clone())
        .permanent(P1, pinger)
        .card_in_hand(P0, smite())
        .card_in_hand(P1, smite())
        .permanent(
            P1,
            creature("Wisp", 1, 1).with_keywords(&[Keyword::Hexproof]),
        )
        .build();
    let wisp = bf(&s, P1, "Wisp");
    assert!(try_cast_named(&s, P0, "Smite", vec![Target::Object(wisp)]).is_err());
    let mine = bf(&s, P0, "Pinger");
    assert!(
        activate(
            &s,
            P0,
            mine,
            0,
            vec![Target::Object(wisp)],
            Payment::default()
        )
        .is_err()
    );
    // Its controller targets it freely.
    let s = pass(&s);
    let theirs = bf(&s, P1, "Pinger");
    assert!(
        activate(
            &s,
            P1,
            theirs,
            0,
            vec![Target::Object(wisp)],
            Payment::default()
        )
        .is_ok()
    );
    assert!(try_cast_named(&s, P1, "Smite", vec![Target::Object(wisp)]).is_ok());
}

/// Rule 702.11c: a player with hexproof (Leyline of Sanctity) can't be the
/// target of their opponents' spells, but can of their own.
#[test]
fn a_player_with_hexproof_is_targeted_only_by_themselves() {
    let s = Scenario::new()
        .battlefield(P1, &[LEYLINE_OF_SANCTITY])
        .card_in_hand(P0, instant("Drain", vec![TargetSpec::player()], lose(0, 2)))
        .card_in_hand(P1, instant("Drain", vec![TargetSpec::player()], lose(0, 2)))
        .build();
    assert!(try_cast_named(&s, P0, "Drain", vec![Target::Player(P1)]).is_err());
    assert!(try_cast_named(&s, P0, "Drain", vec![Target::Player(P0)]).is_ok());
    let s = pass(&s);
    let s = resolve_top(&cast_named(&s, P1, "Drain", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

/// Rules 702.11d / 702.11f: "hexproof from red and from blue" is two
/// hexproof abilities: an opponent's red or blue spell, or an ability from
/// a blue source, can't target it; a green spell can, and so can its
/// controller's red spell.
#[test]
fn hexproof_from_qualities_stops_only_those_qualities_of_opponents() {
    let from = |c: Color| Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).color(c));
    let warded = creature("Prism", 2, 2)
        .with_ability(from(Color::Red))
        .with_ability(from(Color::Blue));
    let blue_pinger = CardDefinition::creature(id("Blue Pinger"), "Blue Pinger", "{U}", &[], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: It deals 1 damage to target creature."),
        );
    let shock = |name: &str, cost: &str| {
        instant_costing(
            name,
            cost,
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
    };
    let s = Scenario::new()
        .permanent(P1, warded)
        .permanent(P0, blue_pinger)
        .card_in_hand(P0, shock("Red Shock", "{R}"))
        .card_in_hand(P0, shock("Blue Shock", "{U}"))
        .card_in_hand(P0, shock("Green Shock", "{G}"))
        .card_in_hand(P1, shock("Red Shock", "{R}"))
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let prism = bf(&s, P1, "Prism");
    let at = vec![Target::Object(prism)];
    assert!(try_cast_named(&s, P0, "Red Shock", at.clone()).is_err());
    assert!(try_cast_named(&s, P0, "Blue Shock", at.clone()).is_err());
    assert!(try_cast_named(&s, P0, "Green Shock", at.clone()).is_ok());
    let pinger = bf(&s, P0, "Blue Pinger");
    assert!(activate(&s, P0, pinger, 0, at.clone(), Payment::default()).is_err());
    let s = pass(&s);
    assert!(try_cast_named(&s, P1, "Red Shock", at).is_ok());
}

/// Rules 702.11d-e: "hexproof from activated and triggered abilities" stops
/// an opponent's abilities, whatever their source, not their spells nor its
/// controller's abilities, and goes with an effect that removes hexproof. A
/// filter naming hexproof finds it.
#[test]
fn hexproof_from_activated_and_triggered_abilities_lets_spells_through() {
    let warded = creature("Drake", 3, 2).with_ability(Ability::HexproofFromAbilities);
    let pinger = || {
        creature("Pinger", 1, 1)
            .with_ability(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::damage(1, 0),
                )
                .with_text("{T}: It deals 1 damage to target creature."),
            )
            .with_ability(Ability::triggered(
                Trigger::enters(ObjectFilter::creature()),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::damage(1, 0),
            ))
    };
    let shock = |name: &str, filter: ObjectFilter| {
        instant(
            name,
            vec![TargetSpec::object(filter)],
            Effect::Continuous {
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Hexproof],
                    ..Default::default()
                }),
                what: Objects::Target(0),
                until_end_of_turn: true,
            },
        )
    };
    let s = Scenario::new()
        .permanent(P1, warded)
        .permanent(P1, pinger())
        .permanent(P0, pinger())
        .card_in_hand(P0, shock("Shock", ObjectFilter::creature()))
        .card_in_hand(
            P0,
            shock(
                "Wardbreak",
                ObjectFilter::creature().with_keyword(Keyword::Hexproof),
            ),
        )
        .card_in_hand(P0, creature("Squire", 1, 1))
        .build();
    let drake = bf(&s, P1, "Drake");
    let at = || vec![Target::Object(drake)];
    let mine = bf(&s, P0, "Pinger");
    assert!(activate(&s, P0, mine, 0, at(), Payment::default()).is_err());
    assert!(try_cast_named(&s, P0, "Shock", at()).is_ok());
    // A triggered ability can only target the other creature.
    let entered = resolve_top(&cast_named(&s, P0, "Squire", vec![]));
    let target = |id| {
        apply(
            &entered,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(drake).is_err());
    assert!(target(bf(&s, P1, "Pinger")).is_ok());
    // Its controller's own ability can target it.
    let theirs = bf(&s, P1, "Pinger");
    assert!(activate(&pass(&s), P1, theirs, 0, at(), Payment::default()).is_ok());
    let s = resolve_top(&cast_named(&s, P0, "Wardbreak", at()));
    assert!(activate(&s, P0, mine, 0, at(), Payment::default()).is_ok());
}

/// Rules 702.18a / 702.18b / 608.2b: shroud stops abilities as well as
/// spells, its controller's too; two instances are no different from one;
/// and a creature that gained shroud in response is an illegal target, so
/// a spell with no other target doesn't resolve (no life gained).
#[test]
fn shroud_stops_every_spell_and_ability_and_is_checked_on_resolution() {
    let pinger = creature("Pinger", 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: It deals 1 damage to target creature."),
    );
    let veiled = creature("Veil", 2, 2).with_keywords(&[Keyword::Shroud, Keyword::Shroud]);
    let s = Scenario::new()
        .permanent(P0, pinger)
        .permanent(P0, veiled)
        .card_in_hand(P0, smite())
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .permanent(P1, creature("Ox", 3, 3))
        .build();
    let veil = bf(&s, P0, "Veil");
    let pinger = bf(&s, P0, "Pinger");
    assert!(
        activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Object(veil)],
            Payment::default()
        )
        .is_err()
    );
    assert!(try_cast_named(&s, P0, "Smite", vec![Target::Object(veil)]).is_err());

    let ox = bf(&s, P1, "Ox");
    let s = pass(&cast_named(&s, P0, "Smite", vec![Target::Object(ox)]));
    let s = resolve_top(&cast_named(&s, P1, "Cloak", vec![Target::Object(ox)]));
    let s = resolve_top(&s);
    assert!(s.object(ox).is_some());
    assert_eq!(s.player(P0).life, 20, "the spell didn't resolve");
    assert!(s.find_in_graveyard_named(P0, "Smite").is_some());
}

/// Rules 702.16b / 608.2b: protection from red stops red spells (its
/// controller's too) and abilities from red sources targeting it; a
/// creature that gained protection from red in response is an illegal
/// target for the red spell, which doesn't resolve.
#[test]
fn protection_stops_targeting_by_that_quality_and_is_checked_on_resolution() {
    let red = || ObjectFilter::in_zone(FilterZone::Any).color(Color::Red);
    let red_pinger = CardDefinition::creature(id("Red Pinger"), "Red Pinger", "{R}", &[], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: It deals 1 damage to target creature."),
        );
    let shield = instant(
        "Ward Off Fire",
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::gain_ability(Objects::Target(0), Ability::ProtectionFrom(red())),
    );
    let red_smite = instant_costing(
        "Red Smite",
        "{R}",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, red_pinger)
        .permanent(
            P0,
            creature("Monk", 2, 2).with_ability(Ability::ProtectionFrom(red())),
        )
        .permanent(P1, creature("Ox", 3, 3))
        .card_in_hand(P0, red_smite)
        .card_in_hand(P0, smite())
        .card_in_hand(P1, shield)
        .mana(P0, ManaType::Red, 1)
        .build();
    let monk = bf(&s, P0, "Monk");
    let pinger = bf(&s, P0, "Red Pinger");
    assert!(try_cast_named(&s, P0, "Red Smite", vec![Target::Object(monk)]).is_err());
    assert!(
        activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Object(monk)],
            Payment::default()
        )
        .is_err()
    );
    assert!(try_cast_named(&s, P0, "Smite", vec![Target::Object(monk)]).is_ok());

    let ox = bf(&s, P1, "Ox");
    let s = pass(&cast_named(&s, P0, "Red Smite", vec![Target::Object(ox)]));
    let s = resolve_top(&cast_named(
        &s,
        P1,
        "Ward Off Fire",
        vec![Target::Object(ox)],
    ));
    let s = resolve_top(&s);
    assert!(s.object(ox).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 702.21a: ward triggers when the permanent becomes the target of a
/// spell or ability an opponent controls, an activated ability included,
/// and counters it unless its controller pays; its controller's own spells
/// don't trigger it.
#[test]
fn ward_triggers_on_an_opponents_ability_but_not_its_controllers_spell() {
    let pinger = creature("Pinger", 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: It deals 1 damage to target creature."),
    );
    let s = Scenario::new()
        .permanent(P0, pinger)
        .permanent(
            P1,
            creature("Warden", 2, 2).with_ability(Ability::ward("{1}", 0)),
        )
        .card_in_hand(
            P1,
            instant("Bless", vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
        )
        .build();
    let warden = bf(&s, P1, "Warden");
    let pinger = bf(&s, P0, "Pinger");
    let s1 = activate(
        &s,
        P0,
        pinger,
        0,
        vec![Target::Object(warden)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s1.stack.len(), 2, "the ability and ward");
    // Ward resolves; P0 can't pay {1}, so the ability is countered.
    let s1 = resolve_top(&s1);
    let s1 = if s1.pending.is_some() {
        pay(&s1, P0, None)
    } else {
        s1
    };
    let s1 = resolve_all(&s1);
    assert_eq!(damage(&s1, warden), 0, "the ability was countered");

    let s2 = pass(&s);
    let s2 = cast_named(&s2, P1, "Bless", vec![Target::Object(warden)]);
    assert_eq!(
        s2.stack.len(),
        1,
        "its controller's spell doesn't trigger ward"
    );
}

/// Rules 702.11e / 702.11d: an effect that makes a creature lose hexproof
/// removes its "hexproof from red" too, and one that lets a player target
/// as though there were no hexproof lets them target a creature with
/// "hexproof from red".
#[test]
fn losing_or_ignoring_hexproof_covers_hexproof_from_a_quality() {
    let red_shock = instant_costing(
        "Red Shock",
        "{R}",
        vec![TargetSpec::creature()],
        Effect::damage(1, 0),
    );
    let strip = instant(
        "Strip",
        vec![],
        Effect::Continuous {
            what: Objects::Matching(ObjectFilter::permanent().opponent_controls()),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_keywords: vec![Keyword::Hexproof],
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let see = instant(
        "See Through",
        vec![],
        Effect::grant_player_abilities(vec![Ability::Static(
            StaticAbility::TargetAsThoughNoHexproof {
                players: Who::Opponent,
                objects: ObjectFilter::creature().opponent_controls(),
            },
        )]),
    );
    let s = Scenario::new()
        .permanent(
            P1,
            creature("Ember Ward", 2, 2).with_ability(Ability::HexproofFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
            )),
        )
        .card_in_hand(P0, red_shock)
        .card_in_hand(P0, strip)
        .card_in_hand(P0, see)
        .mana(P0, ManaType::Red, 1)
        .build();
    let ward = vec![Target::Object(bf(&s, P1, "Ember Ward"))];
    assert!(try_cast_named(&s, P0, "Red Shock", ward.clone()).is_err());
    let stripped = resolve_top(&cast_named(&s, P0, "Strip", vec![]));
    assert!(try_cast_named(&stripped, P0, "Red Shock", ward.clone()).is_ok());
    let seen = resolve_top(&cast_named(&s, P0, "See Through", vec![]));
    assert!(try_cast_named(&seen, P0, "Red Shock", ward).is_ok());
}

/// Rule 115.7d: choosing new targets for a copy, a target may be left as it
/// was even though it's illegal now (the Ox gained shroud); a changed
/// target must be legal (not a hexproof creature of an opponent).
#[test]
fn new_targets_may_keep_an_illegal_target_but_not_choose_one() {
    let s = Scenario::new()
        .card_in_hand(P0, smite())
        .card_in_hand(
            P0,
            instant("Echo", vec![TargetSpec::spell()], Effect::copy_spell(0)),
        )
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .permanent(P1, creature("Ox", 3, 3))
        .permanent(
            P1,
            creature("Wisp", 1, 1).with_keywords(&[Keyword::Hexproof]),
        )
        .build();
    let ox = bf(&s, P1, "Ox");
    let wisp = bf(&s, P1, "Wisp");
    let s = pass(&cast_named(&s, P0, "Smite", vec![Target::Object(ox)]));
    let s = resolve_top(&cast_named(&s, P1, "Cloak", vec![Target::Object(ox)]));
    let spell = s.stack[0].source_object();
    let s = resolve_top(&cast_named(&s, P0, "Echo", vec![Target::Object(spell)]));
    let choose = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose(vec![Target::Object(wisp)]).is_err());
    let s = resolve_all(&choose(vec![Target::Object(ox)]).unwrap());
    assert!(
        s.object(ox).is_some(),
        "neither the copy nor the spell resolved"
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 115.9b: "target spell that targets a creature you control" checks
/// the spell's targets as they are now: once the creature it targeted has
/// left the battlefield, that target is ignored, so the spell no longer
/// qualifies.
#[test]
fn a_spell_that_targets_something_is_judged_by_its_targets_now() {
    let spec =
        TargetSpec::object(ObjectFilter::spell().targeting(ObjectFilter::creature().you_control()));
    let s = Scenario::new()
        .card_in_hand(P1, smite())
        .card_in_hand(
            P0,
            instant(
                "Recall",
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .permanent(P0, creature("Ox", 3, 3))
        .active_player(P1)
        .build();
    let ox = bf(&s, P0, "Ox");
    let s = pass(&cast_named(&s, P1, "Smite", vec![Target::Object(ox)]));
    let spell = s.stack[0].source_object();
    assert!(
        s.legal_targets(&spec, P0, None)
            .contains(&Target::Object(spell))
    );
    let s = cast_named(&s, P0, "Recall", vec![Target::Object(ox)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand_named(P0, "Ox").is_some());
    assert!(
        !s.legal_targets(&spec, P0, None)
            .contains(&Target::Object(spell))
    );
}

/// Rule 601.2d: the division is announced as the spell is cast: all of it,
/// every unit to one of the targets (so each target gets at least one).
#[test]
fn a_divided_spell_divides_exactly_its_total() {
    let s = Scenario::new()
        .card_in_hand(P0, split_bolt())
        .permanent(P1, creature("Ox", 5, 5))
        .build();
    let ox = Target::Object(bf(&s, P1, "Ox"));
    let p1 = Target::Player(P1);
    assert!(
        try_cast_named(&s, P0, "Split Bolt", vec![ox, p1]).is_err(),
        "only 2 of 4"
    );
    assert!(
        try_cast_named(&s, P0, "Split Bolt", vec![ox, ox, ox, p1, p1]).is_err(),
        "5 of 4"
    );
    let s = resolve_top(&cast_named(&s, P0, "Split Bolt", vec![ox, p1, p1, p1]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(damage(&s, ox_id(&s)), 1);
}

fn ox_id(s: &GameState) -> ObjectId {
    bf(s, P1, "Ox")
}

/// Rules 115.7 / 702.21a: a creature a spell's target is changed to
/// becomes the target of that spell, so its ward triggers.
#[test]
fn changing_a_target_to_a_ward_creature_triggers_ward() {
    let s = Scenario::new()
        .card_in_hand(P0, smite())
        .card_in_hand(P0, sidestep())
        .permanent(P1, creature("Ox", 3, 3))
        .permanent(
            P1,
            creature("Warden", 2, 2).with_ability(Ability::ward("{3}", 0)),
        )
        .build();
    let ox = bf(&s, P1, "Ox");
    let warden = bf(&s, P1, "Warden");
    let s = cast_named(&s, P0, "Smite", vec![Target::Object(ox)]);
    let spell = s.stack[0].source_object();
    let s = resolve_top(&cast_named(&s, P0, "Sidestep", vec![Target::Object(spell)]));
    let s = choose_targets(&s, P0, vec![Target::Object(warden)]);
    assert_eq!(s.stack.len(), 2, "Smite and the ward trigger");
}

/// Rule 608.2b: with every instance of "target" illegal (both creatures
/// gained shroud), the spell doesn't resolve: no creature is destroyed and
/// the untargeted "you gain 3 life" doesn't happen either.
#[test]
fn a_spell_whose_every_target_is_illegal_doesnt_resolve() {
    let card = instant(
        "Double Smite",
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Destroy(Objects::Target(1)),
            Effect::gain_life(3),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .card_in_hand(P1, grant("Cloak", Keyword::Shroud))
        .permanent(P1, creature("Ox", 3, 3))
        .permanent(P1, creature("Elk", 3, 3))
        .build();
    let ox = bf(&s, P1, "Ox");
    let elk = bf(&s, P1, "Elk");
    let s = pass(&cast_named(
        &s,
        P0,
        "Double Smite",
        vec![Target::Object(ox), Target::Object(elk)],
    ));
    let s = cast_named(&s, P1, "Cloak", vec![Target::Object(ox)]);
    let s = cast_named(&s, P1, "Cloak", vec![Target::Object(elk)]);
    let s = resolve_all(&s);
    assert!(s.object(ox).is_some() && s.object(elk).is_some());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard_named(P0, "Double Smite").is_some());
}

/// Rule 608.2b: "if the source of an ability has left the zone it was in,
/// its last known information is used" in checking its targets: "target
/// creature with power less than this creature's power" stays legal after
/// the 3/3 source was returned to its owner's hand in response.
#[test]
fn an_abilitys_targets_are_checked_against_its_source_as_it_last_existed() {
    let bully = creature("Bully", 3, 3).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                )),
            )],
            Effect::damage(1, 0),
        )
        .with_text(
            "{T}: This creature deals 1 damage to target creature with power less than this creature's power.",
        ),
    );
    let s = Scenario::new()
        .permanent(P0, bully)
        .permanent(P1, creature("Ox", 2, 2))
        .card_in_hand(
            P1,
            instant(
                "Recall",
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .build();
    let bully = bf(&s, P0, "Bully");
    let ox = bf(&s, P1, "Ox");
    let s = activate(
        &s,
        P0,
        bully,
        0,
        vec![Target::Object(ox)],
        Payment::default(),
    )
    .unwrap();
    let s = pass(&s);
    let s = resolve_top(&cast_named(&s, P1, "Recall", vec![Target::Object(bully)]));
    assert!(s.find_in_hand_named(P0, "Bully").is_some());
    let s = resolve_top(&s);
    assert_eq!(damage(&s, ox), 1, "the target stayed legal");
}

/// Rules 115.1d / 603.3d / 702.11b: a triggered ability's targets are
/// chosen as it's put on the stack: an opponent's hexproof creature can't
/// be chosen, so with no other legal target the ability is removed.
#[test]
fn a_triggered_ability_cant_target_an_opponents_hexproof_creature() {
    let striker = creature("Striker", 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::damage(2, 0),
        )
        .with_text(
            "When this creature enters, it deals 2 damage to target creature an opponent controls.",
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, striker)
        .permanent(
            P1,
            creature("Wisp", 1, 1).with_keywords(&[Keyword::Hexproof]),
        )
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Striker", vec![]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.stack.is_empty(), "the trigger had no legal target");
    assert!(s.find_on_battlefield_named(P1, "Wisp").is_some());
}

/// Rule 608.2b, and an exception to it: "this ability still resolves if its
/// target becomes illegal". What it says of the target does nothing, the
/// rest happens.
#[test]
fn an_ability_that_still_resolves_without_its_target() {
    let bargain = |spec: TargetSpec| {
        CardDefinition::sorcery(OracleId::new("test-bargain"), "Test Bargain", "{0}").spell(
            vec![spec],
            Effect::seq(vec![
                Effect::pump(Objects::Target(0), 1, 1),
                Effect::gain_life(3),
            ]),
        )
    };
    for (spec, life) in [
        (TargetSpec::creature(), 20),
        (TargetSpec::creature().resolves_without(), 23),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P0, bargain(spec))
            .hand(P1, &[UNSUMMON])
            .mana(P1, ManaType::Blue, 1)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-bargain"),
            vec![Target::Object(bear)],
            Payment::default(),
        );
        let s = act(&s, GameAction::pass(P0));
        let s = resolve_top(&cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, life);
    }
}
