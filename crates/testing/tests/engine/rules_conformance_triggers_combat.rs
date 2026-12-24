//! Rules-conformance suite for triggered abilities, resolution, timing and
//! combat, written from the Comprehensive Rules text: handling triggered
//! abilities (603), resolving spells and abilities (608), timing and
//! priority (117), special actions (116), and the combat phase (506-511).
//! Behaviour other files already test by rule number isn't repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::stack::StackSource;
use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// A vanilla creature.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Beast"],
        power,
        toughness,
    )
}

/// An instant costing {0}.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

/// A permanent with "{0}: `effect`".
fn free_effect(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            targets,
            effect,
        )
        .with_text("{0}: Do it."),
    )
}

/// An enchantment with one triggered ability.
fn watcher(name: &str, trigger: Trigger, effect: Effect) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::triggered(trigger, vec![], effect).with_text("Whenever it happens, do it."),
    )
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on {player}'s battlefield"))
}

/// `player` casts the card named `name` from their hand, paying from the
/// pool, and everybody passes until it has resolved.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    let s = cast_from(s, player, card, targets, Payment::from_pool()).unwrap();
    resolve_top(&s)
}

/// `player` activates the first ability of their permanent `name` and it
/// resolves.
fn use_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let source = named(s, player, name);
    resolve_top(&activate(s, player, source, 0, targets, Payment::default()).unwrap())
}

fn target(id: ObjectId) -> Target {
    Target::Object(id)
}

fn any_creature() -> Vec<TargetSpec> {
    vec![TargetSpec::object(ObjectFilter::creature())]
}

/// A 1/1 Soldier token.
fn soldier() -> CardDefinition {
    CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1)
}

/// "Create a 1/1 Soldier token that's tapped and attacking."
fn soldier_attacking() -> Effect {
    Effect::seq(vec![
        Effect::create_tokens(soldier(), 1)
            .tapped()
            .named("created"),
        Effect::PutIntoCombatAttacking(Objects::named("created")),
    ])
}

fn soldier_id(s: &GameState) -> ObjectId {
    s.permanents()
        .find(|o| o.card.name == "Soldier Token")
        .expect("a Soldier token")
        .id
}

/// Plays on until the defending player is asked to declare blockers.
fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn declare_blocks(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> GameState {
    act(
        s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
    )
}

/// Both players pass until the turn reaches `step`.
fn to_step(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && s.pending.is_none())
}

fn abilities_on_stack(s: &GameState) -> usize {
    s.stack
        .iter()
        .filter(|e| matches!(e.source, StackSource::Ability { .. }))
        .count()
}

// ----- 506: the combat phase -------------------------------------------------

/// Rule 506.4a: once declared, an attacker that becomes unable to attack,
/// and a blocker that becomes unable to block, stay in combat; the
/// attacker still deals its damage.
#[test]
fn rule_506_4a_restrictions_dont_remove_a_declared_creature_from_combat() {
    let pacify = Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock);
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, creature("Lone Raider", 3, 3))
        .permanent(P1, creature("Guard", 1, 4))
        .card_in_hand(P0, instant("Pacify", any_creature(), pacify.clone()))
        .card_in_hand(P1, instant("Their Pacify", any_creature(), pacify))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let lone = named(&s, P0, "Lone Raider");
    let guard = named(&s, P1, "Guard");
    let s = attack(&s, P0, &[raider, lone], P1);
    // P0 casts on its own attacker; it stays attacking.
    let s = cast_named(&s, P0, "Pacify", vec![target(raider)]);
    assert!(s.object(raider).unwrap().is_attacking());
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[(guard, lone)]);
    // P1 makes its own blocker unable to block; it stays blocking.
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Their Pacify", vec![target(guard)]);
    assert!(s.object(guard).unwrap().is_blocking());
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "the Raider's damage");
    assert_eq!(s.object(guard).unwrap().damage, 3, "the blocked one's");
}

/// Rule 506.4b: tapping a blocker or untapping an attacker doesn't remove
/// it from combat or stop its combat damage.
#[test]
fn rule_506_4b_tapping_or_untapping_doesnt_remove_from_combat() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, creature("Brawler", 3, 3))
        .permanent(P1, creature("Guard", 2, 4))
        .card_in_hand(
            P0,
            instant("Tap It", any_creature(), Effect::Tap(Objects::Target(0))),
        )
        .card_in_hand(
            P0,
            instant(
                "Untap It",
                any_creature(),
                Effect::Untap(Objects::Target(0)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let brawler = named(&s, P0, "Brawler");
    let guard = named(&s, P1, "Guard");
    let s = attack(&s, P0, &[raider, brawler], P1);
    assert!(s.object(raider).unwrap().tapped);
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[(guard, brawler)]);
    let s = cast_named(&s, P0, "Tap It", vec![target(guard)]);
    let s = cast_named(&s, P0, "Untap It", vec![target(raider)]);
    let (g, r) = (s.object(guard).unwrap(), s.object(raider).unwrap());
    assert!(g.tapped && g.is_blocking());
    assert!(!r.tapped && r.is_attacking());
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "the untapped attacker's damage");
    assert_eq!(s.object(brawler).unwrap().damage, 2, "the tapped blocker's");
}

/// Rule 506.4c: a creature attacking a planeswalker that has left the
/// battlefield is still attacking, may be blocked, and if unblocked deals
/// no combat damage (510.1b).
#[test]
fn rule_506_4c_attacking_a_planeswalker_that_left() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, creature("Other Raider", 2, 2))
        .permanent(P1, test_jace())
        .permanent(P1, creature("Guard", 1, 4))
        .card_in_hand(
            P0,
            instant(
                "Unmake",
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let other = named(&s, P0, "Other Raider");
    let jace = named(&s, P1, "Test Jace");
    let guard = named(&s, P1, "Guard");
    let at_jace = |a| AttackDeclaration {
        attacker: a,
        target: AttackTarget::Planeswalker(jace),
    };
    let s = act(
        &s,
        GameAction::declare_attackers(P0, vec![at_jace(raider), at_jace(other)]).build(),
    );
    let s = cast_named(&s, P0, "Unmake", vec![target(jace)]);
    assert!(s.object(jace).is_none_or(|o| !o.is_on_battlefield()));
    assert!(s.object(raider).unwrap().is_attacking());
    assert!(s.object(other).unwrap().is_attacking());
    let s = to_blockers(&s);
    // It may still be blocked.
    let s = declare_blocks(&s, &[(guard, other)]);
    assert!(s.object(other).unwrap().blocked);
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20, "the unblocked one dealt no damage");
    assert_eq!(s.object(guard).unwrap().damage, 2);
}

/// Rules 506.3d / 508.4d: a creature put onto the battlefield attacking
/// during the declare blockers step enters unblocked and deals its damage;
/// it stays unblocked until an effect says it becomes blocked.
#[test]
fn rule_506_3d_entering_attacking_after_blockers_is_unblocked() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, free_effect("Horn", vec![], soldier_attacking()))
        .permanent(P1, creature("Guard", 1, 4))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let guard = named(&s, P1, "Guard");
    let s = attack(&s, P0, &[raider], P1);
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[(guard, raider)]);
    let s = use_named(&s, P0, "Horn", vec![]);
    let soldier = soldier_id(&s);
    let o = s.object(soldier).unwrap();
    assert!(o.is_attacking() && !o.blocked, "an unblocked creature");
    let after = to_step(&s, Step::EndOfCombat);
    assert_eq!(after.player(P1).life, 19);

    // Rule 508.4d: until an effect says it becomes blocked.
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, free_effect("Horn", vec![], soldier_attacking()))
        .card_in_hand(
            P1,
            instant(
                "Curtain",
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().unblocked(),
                )],
                Effect::BecomeBlocked(Objects::Target(0)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[]);
    let s = use_named(&s, P0, "Horn", vec![]);
    let soldier = soldier_id(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Curtain", vec![target(soldier)]);
    assert!(s.object(soldier).unwrap().blocked);
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "only the Raider's damage");
}

/// Rules 506.3c / 508.4a: a creature put onto the battlefield attacking
/// the planeswalker another creature attacks, after that planeswalker has
/// left the battlefield, enters but is never an attacking creature; 508.4b:
/// likewise a creature already on the battlefield the effect says is
/// attacking it.
#[test]
fn rule_506_3c_entering_attacking_a_planeswalker_that_left() {
    let join = Effect::seq(vec![
        Effect::create_tokens(soldier(), 1)
            .tapped()
            .named("created"),
        Effect::PutIntoCombatAttackingAs {
            what: Objects::named("created"),
            like: Objects::Target(0),
        },
        Effect::PutIntoCombatAttackingAs {
            what: Objects::Target(1),
            like: Objects::Target(0),
        },
    ]);
    let targets = vec![
        TargetSpec::object(ObjectFilter::creature().attacking()),
        TargetSpec::object(ObjectFilter::creature().you_control()),
    ];
    let build = || {
        Scenario::new()
            .turn(2)
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Raider", 2, 2))
            .permanent(P0, creature("Reserve", 2, 2))
            .permanent(P0, free_effect("Horn", targets.clone(), join.clone()))
            .permanent(P1, test_jace())
            .card_in_hand(
                P0,
                instant(
                    "Unmake",
                    vec![TargetSpec::object(ObjectFilter::permanent())],
                    Effect::Destroy(Objects::Target(0)),
                ),
            )
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let declare = |s: &GameState| {
        let raider = named(s, P0, "Raider");
        let jace = named(s, P1, "Test Jace");
        act(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: raider,
                    target: AttackTarget::Planeswalker(jace),
                }],
            )
            .build(),
        )
    };
    // With the planeswalker still there, both attack it.
    let s = declare(&build());
    let (raider, reserve, jace) = (
        named(&s, P0, "Raider"),
        named(&s, P0, "Reserve"),
        named(&s, P1, "Test Jace"),
    );
    let s = use_named(&s, P0, "Horn", vec![target(raider), target(reserve)]);
    assert_eq!(
        s.object(soldier_id(&s)).unwrap().attacking,
        Some(AttackTarget::Planeswalker(jace))
    );
    assert_eq!(
        s.object(reserve).unwrap().attacking,
        Some(AttackTarget::Planeswalker(jace))
    );

    // Once it's gone, neither is attacking.
    let s = declare(&build());
    let s = cast_named(&s, P0, "Unmake", vec![target(jace)]);
    let s = use_named(&s, P0, "Horn", vec![target(raider), target(reserve)]);
    let soldier = soldier_id(&s);
    assert!(s.object(soldier).unwrap().is_on_battlefield());
    assert_eq!(s.object(soldier).unwrap().attacking, None);
    assert_eq!(s.object(reserve).unwrap().attacking, None);
}

/// Rules 506.3e / 509.4a: a creature put onto the battlefield blocking an
/// attacker that's no longer attacking enters but isn't blocking; nor is
/// one that enters under the control of a player who isn't a defending
/// player for that attacker.
#[test]
fn rule_506_3e_entering_blocking_a_creature_that_isnt_attacking_you() {
    let ambush = |for_whom: PlayerRef| {
        Effect::seq(vec![
            Effect::create_tokens_for(for_whom, soldier(), Amount::Fixed(1)).named("created"),
            Effect::PutIntoCombatBlocking {
                what: Objects::named("created"),
                attacker: Objects::Target(0),
            },
        ])
    };
    let attackers = vec![TargetSpec::object(ObjectFilter::creature())];
    let build = || {
        Scenario::new()
            .turn(2)
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Raider", 2, 2))
            .card_in_hand(
                P1,
                instant("Ambush", attackers.clone(), ambush(PlayerRef::Controller)),
            )
            .card_in_hand(
                P1,
                instant(
                    "Gift Ambush",
                    attackers.clone(),
                    ambush(PlayerRef::EachOpponent),
                ),
            )
            .card_in_hand(
                P1,
                instant(
                    "Retreat",
                    any_creature(),
                    Effect::RemoveFromCombat(Objects::Target(0)),
                ),
            )
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let start = || {
        let s = build();
        let raider = named(&s, P0, "Raider");
        let s = attack(&s, P0, &[raider], P1);
        (act(&s, GameAction::pass(P0)), raider)
    };
    // The control case: a blocker for the attacking creature.
    let (s, raider) = start();
    let s = cast_named(&s, P1, "Ambush", vec![target(raider)]);
    let o = s.object(soldier_id(&s)).unwrap();
    assert_eq!(o.blocking, vec![raider]);
    assert!(s.object(raider).unwrap().blocked);

    // The attacker was removed from combat first.
    let (s, raider) = start();
    let s = cast_named(&s, P1, "Retreat", vec![target(raider)]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Ambush", vec![target(raider)]);
    let o = s.object(soldier_id(&s)).unwrap();
    assert!(o.is_on_battlefield());
    assert!(!o.is_blocking());

    // It enters under the attacking player's control.
    let (s, raider) = start();
    let s = cast_named(&s, P1, "Gift Ambush", vec![target(raider)]);
    let o = s.object(soldier_id(&s)).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.is_blocking());
    assert!(!s.object(raider).unwrap().blocked);
}

/// Rule 509.4b: a creature put onto the battlefield blocking isn't
/// affected by restrictions on declaring blockers: a creature without
/// flying or reach blocks a flier.
#[test]
fn rule_509_4b_entering_blocking_ignores_block_restrictions() {
    let flier = creature("Flier", 2, 2).with_keywords(&[Keyword::Flying]);
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, flier)
        .card_in_hand(
            P1,
            instant(
                "Ambush",
                any_creature(),
                Effect::seq(vec![
                    Effect::create_tokens(soldier(), 1).named("created"),
                    Effect::PutIntoCombatBlocking {
                        what: Objects::named("created"),
                        attacker: Objects::Target(0),
                    },
                ]),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let flier = named(&s, P0, "Flier");
    let s = attack(&s, P0, &[flier], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Ambush", vec![target(flier)]);
    let soldier = soldier_id(&s);
    assert_eq!(s.object(soldier).unwrap().blocking, vec![flier]);
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.object(soldier).is_none_or(|o| !o.is_on_battlefield()));
}

/// Rule 506.8: "cast this spell only during combat" can't be cast outside
/// combat; 506.8c: it can be during any combat phase of the turn, the
/// additional one included.
#[test]
fn rule_506_8c_during_combat_in_any_combat_phase() {
    let battle_cry = CardDefinition::instant(OracleId::new("test-cry"), "Cry", "{0}")
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: false,
        }))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .permanent(
            P0,
            free_effect("Again", vec![], Effect::additional_combat_and_main_phase()),
        )
        .card_in_hand(P0, battle_cry.clone())
        .card_in_hand(P0, battle_cry)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cry = s.find_in_hand_named(P0, "Cry").unwrap();
    assert!(cast_from(&s, P0, cry, vec![], Payment::from_pool()).is_err());
    // Rule 500.8: the additional combat comes after this main phase, then
    // the turn's regular one... cast once in each.
    let s = use_named(&s, P0, "Again", vec![]);
    let s = to_step(&s, Step::BeginningOfCombat);
    let s = cast_named(&s, P0, "Cry", vec![]);
    assert_eq!(s.player(P0).life, 21);
    let s = to_step(&s, Step::PostcombatMain);
    let cry = s.find_in_hand_named(P0, "Cry").unwrap();
    assert!(cast_from(&s, P0, cry, vec![], Payment::from_pool()).is_err());
    let s = to_step(&s, Step::BeginningOfCombat);
    let s = cast_named(&s, P0, "Cry", vec![]);
    assert_eq!(s.player(P0).life, 22, "in the second combat phase too");
}

/// Rule 506.8f: "cast this spell only during combat after blockers are
/// declared" can't be cast in a combat whose declare blockers step was
/// skipped (no attackers, 508.8).
#[test]
fn rule_506_8f_after_blockers_with_the_step_skipped() {
    let late = CardDefinition::instant(OracleId::new("test-late"), "Late", "{0}")
        .with_ability(Ability::CastOnly(Condition::DuringCombatAfterBlockers))
        .spell(vec![], Effect::gain_life(1));
    let build = || {
        Scenario::new()
            .turn(2)
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Raider", 2, 2))
            .card_in_hand(P0, late.clone())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    // No attackers: on to the end of combat step, where it can't be cast.
    let s = attack(&build(), P0, &[], P1);
    let s = to_step(&s, Step::EndOfCombat);
    let card = s.find_in_hand_named(P0, "Late").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    // With an attacker, it can be in the same step.
    let s = build();
    let raider = named(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    let card = s.find_in_hand_named(P0, "Late").unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not before blockers are declared"
    );
    let s = to_step(&s, Step::EndOfCombat);
    let s = cast_named(&s, P0, "Late", vec![]);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 506.8g: "activate only during combat" applies to abilities as
/// 506.8 does to spells.
#[test]
fn rule_506_8g_an_ability_activated_only_during_combat() {
    let Ability::Activated(mut a) = Ability::activated(vec![], vec![], Effect::gain_life(1)) else {
        unreachable!()
    };
    a.condition = Some(Condition::DuringCombat {
        before_blockers: false,
    });
    let statue = CardDefinition::artifact(OracleId::new("test-statue"), "Statue", "{0}")
        .with_ability(Ability::Activated(a).with_text("Gain 1 life. Activate only during combat."));
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .permanent(P0, statue)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let statue = named(&s, P0, "Statue");
    assert!(activate(&s, P0, statue, 0, vec![], Payment::default()).is_err());
    let s = to_step(&s, Step::BeginningOfCombat);
    let s = resolve_top(&activate(&s, P0, statue, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

// ----- 508: declare attackers ------------------------------------------------

/// Rules 508.1k / 509.1g: declared attackers and blockers stay attacking
/// and blocking through the combat damage step, and stop being so as the
/// combat phase ends (511.3).
#[test]
fn rule_508_1k_attackers_and_blockers_remain_until_combat_ends() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P1, creature("Guard", 1, 4))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let guard = named(&s, P1, "Guard");
    let s = attack(&s, P0, &[raider], P1);
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[(guard, raider)]);
    let s = to_step(&s, Step::EndOfCombat);
    assert!(s.object(raider).unwrap().is_attacking());
    assert!(s.object(guard).unwrap().is_blocking());
    let s = to_step(&s, Step::PostcombatMain);
    assert!(!s.object(raider).unwrap().is_attacking());
    assert!(!s.object(guard).unwrap().is_blocking());
}

/// Rules 508.1m / 508.3 / 508.3a / 508.3c: "whenever a creature attacks"
/// and "whenever you attack with a creature" trigger as attackers are
/// declared, not for a creature put onto the battlefield attacking.
#[test]
fn rule_508_3a_attack_triggers_only_for_declared_attackers() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, free_effect("Horn", vec![], soldier_attacking()))
        .permanent(
            P0,
            watcher(
                "Attacks",
                Trigger::attacks(ObjectFilter::creature()),
                Effect::gain_life(1),
            ),
        )
        .permanent(
            P0,
            watcher(
                "Attack With",
                Trigger::attack_with(Who::You, ObjectFilter::creature(), 1),
                Effect::gain_life(1),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    assert_eq!(
        abilities_on_stack(&s),
        2,
        "both triggered on the declaration"
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    let s = use_named(&s, P0, "Horn", vec![]);
    assert!(s.object(soldier_id(&s)).unwrap().is_attacking());
    assert!(s.stack.is_empty(), "neither triggers for the Soldier");
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 508.3b: "whenever [a player] is attacked" triggers once as
/// creatures are declared attacking them, not for a creature put onto the
/// battlefield attacking them.
#[test]
fn rule_508_3b_a_player_is_attacked() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, creature("Other Raider", 2, 2))
        .permanent(P0, free_effect("Horn", vec![], soldier_attacking()))
        .permanent(
            P1,
            watcher(
                "Alarm",
                Trigger::AttacksPlayer {
                    attacker: Who::Any,
                    defender: Who::You,
                },
                Effect::gain_life(1),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raiders = [named(&s, P0, "Raider"), named(&s, P0, "Other Raider")];
    let s = attack(&s, P0, &raiders, P1);
    assert_eq!(abilities_on_stack(&s), 1, "once for the player attacked");
    let s = advance_until(&s, |s| s.stack.is_empty());
    let s = use_named(&s, P0, "Horn", vec![]);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 21);
}

/// Rule 508.2a: an attack trigger is checked only as the creature is
/// declared: one that matches only after it has attacked doesn't trigger.
#[test]
fn rule_508_2a_attack_triggers_check_only_at_declaration() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(
            P0,
            watcher(
                "Big Attacks",
                Trigger::attacks(ObjectFilter::creature().min_power(4)),
                Effect::gain_life(1),
            ),
        )
        .card_in_hand(P0, instant("Pump", any_creature(), Effect::pump(0, 3, 3)))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    assert!(s.stack.is_empty());
    let s = cast_named(&s, P0, "Pump", vec![target(raider)]);
    assert_eq!(s.power(raider), Some(5));
    assert!(s.stack.is_empty(), "it didn't trigger afterwards");
}

/// Rule 508.4c: a creature put onto the battlefield attacking isn't
/// affected by restrictions on declaring attackers: one that can't attack
/// enters attacking.
#[test]
fn rule_508_4c_entering_attacking_ignores_attack_restrictions() {
    let walls = CardDefinition::creature_token("Wall", &[Color::White], &["Wall"], 0, 4)
        .with_keywords(&[Keyword::Defender]);
    let wall_attacking = Effect::seq(vec![
        Effect::create_tokens(walls, 1).named("created"),
        Effect::PutIntoCombatAttacking(Objects::named("created")),
    ]);
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, free_effect("Horn", vec![], wall_attacking))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let s = attack(&s, P0, &[raider], P1);
    let s = use_named(&s, P0, "Horn", vec![]);
    let wall = s
        .permanents()
        .find(|o| o.card.name == "Wall Token")
        .unwrap();
    assert_eq!(wall.attacking, Some(AttackTarget::Player(P1)));
}

/// Rule 508.6: a player "attacked" a player only by declaring attackers;
/// a creature put onto the battlefield attacking makes its controller
/// attacking that player but not someone who attacked.
#[test]
fn rule_508_6_attacking_versus_attacked() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, free_effect("Horn", vec![], soldier_attacking()))
        .permanent(
            P0,
            free_effect(
                "Tally",
                vec![],
                Effect::when(Condition::you_attacked_this_turn(), Effect::gain_life(1)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = attack(&s, P0, &[], P1);
    let s = to_step(&s, Step::DeclareAttackers);
    let s = use_named(&s, P0, "Horn", vec![]);
    assert_eq!(
        s.object(soldier_id(&s)).unwrap().attacking,
        Some(AttackTarget::Player(P1)),
        "P0 is attacking P1"
    );
    let s = use_named(&s, P0, "Tally", vec![]);
    assert_eq!(s.player(P0).life, 20, "but didn't attack this turn");
}

/// Rule 508.7b: reselecting what a creature attacks ignores restrictions
/// on declaring attackers: a creature that has since become unable to
/// attack that player may be made to attack them.
#[test]
fn rule_508_7b_reselecting_ignores_attack_restrictions() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P1, test_jace())
        .card_in_hand(
            P0,
            instant(
                "Ward Off",
                any_creature(),
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::cant_attack_player(Who::Opponent),
                ),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Portal",
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::ReselectAttacked(Objects::Target(0)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let jace = named(&s, P1, "Test Jace");
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: raider,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = cast_named(&s, P0, "Ward Off", vec![target(raider)]);
    let s = cast_named(&s, P0, "Portal", vec![target(raider)]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice of what to attack, got {:?}", s.pending);
    };
    let at_p1 = options
        .iter()
        .position(|o| *o == AttackTarget::Player(P1))
        .expect("P1 is an option");
    let s = option(&s, P0, at_p1);
    assert_eq!(
        s.object(raider).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
}

// ----- 509: declare blockers -------------------------------------------------

/// Rules 509.1i / 509.2a: abilities that trigger on blockers being
/// declared go on the stack before the active player gets priority, in
/// APNAP order (the active player's first, so the nonactive player's
/// resolve first).
#[test]
fn rule_509_2a_block_triggers_go_on_the_stack_in_apnap_order() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(
            P0,
            watcher(
                "Blocked Alarm",
                Trigger::BecomesBlocked {
                    what: ObjectFilter::creature().you_control(),
                    each_creature: false,
                    by: None,
                },
                Effect::gain_life(1),
            ),
        )
        .permanent(P1, creature("Guard", 1, 4))
        .permanent(
            P1,
            watcher(
                "Block Alarm",
                Trigger::Blocks {
                    what: ObjectFilter::creature().you_control(),
                    each_creature: false,
                    blocked: None,
                },
                Effect::gain_life(1),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let guard = named(&s, P1, "Guard");
    let s = attack(&s, P0, &[raider], P1);
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[(guard, raider)]);
    assert_eq!(s.priority, Some(P0));
    assert_eq!(s.turn.step, Step::DeclareBlockers);
    let controllers: Vec<PlayerId> = s.stack.iter().map(|e| e.controller).collect();
    assert_eq!(controllers, [P0, P1], "the active player's first (bottom)");
}

/// Rules 509.3 / 509.3c: "whenever [a creature] becomes blocked" triggers
/// once however many creatures block it; it triggers for an effect making
/// an unblocked attacker blocked, and for a creature put onto the
/// battlefield blocking it only while it was unblocked.
#[test]
fn rule_509_3c_becomes_blocked_triggers_once() {
    let blocked_alarm = || {
        watcher(
            "Blocked Alarm",
            Trigger::BecomesBlocked {
                what: ObjectFilter::creature().you_control(),
                each_creature: false,
                by: None,
            },
            Effect::gain_life(1),
        )
    };
    let ambush = instant(
        "Ambush",
        any_creature(),
        Effect::seq(vec![
            Effect::create_tokens(soldier(), 1).named("created"),
            Effect::PutIntoCombatBlocking {
                what: Objects::named("created"),
                attacker: Objects::Target(0),
            },
        ]),
    );
    let build = || {
        Scenario::new()
            .turn(2)
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Raider", 5, 5))
            .permanent(P0, blocked_alarm())
            .permanent(P1, creature("Guard", 1, 1))
            .permanent(P1, creature("Other Guard", 1, 1))
            .card_in_hand(P1, ambush.clone())
            .card_in_hand(
                P1,
                instant(
                    "Curtain",
                    any_creature(),
                    Effect::BecomeBlocked(Objects::Target(0)),
                ),
            )
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    // Two blockers: once.
    let s = build();
    let raider = named(&s, P0, "Raider");
    let guards = [named(&s, P1, "Guard"), named(&s, P1, "Other Guard")];
    let s = to_blockers(&attack(&s, P0, &[raider], P1));
    let s = declare_blocks(&s, &[(guards[0], raider), (guards[1], raider)]);
    assert_eq!(abilities_on_stack(&s), 1);

    // Blocked, then a creature enters blocking it: no second trigger.
    let s = advance_until(&s, |s| s.stack.is_empty());
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Ambush", vec![target(raider)]);
    assert!(s.stack.is_empty(), "it was already blocked");
    assert_eq!(s.player(P0).life, 21);

    // Unblocked, then a creature enters blocking it: it triggers.
    let s = build();
    let raider = named(&s, P0, "Raider");
    let s = to_blockers(&attack(&s, P0, &[raider], P1));
    let s = declare_blocks(&s, &[]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Ambush", vec![target(raider)]);
    assert_eq!(abilities_on_stack(&s), 1);

    // Unblocked, then an effect says it becomes blocked: it triggers.
    let s = build();
    let raider = named(&s, P0, "Raider");
    let s = to_blockers(&attack(&s, P0, &[raider], P1));
    let s = declare_blocks(&s, &[]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Curtain", vec![target(raider)]);
    assert_eq!(abilities_on_stack(&s), 1);
}

/// Rules 603.2c / 509.3c: "whenever one or more creatures you control fight
/// or become blocked" triggers once for the creatures blocked together,
/// for a creature an effect blocks and for a fight, but not for one that
/// was already blocked, nor for another player's.
#[test]
fn rule_509_3c_one_or_more_creatures_fight_or_become_blocked() {
    let mine = || ObjectFilter::creature().you_control();
    let neyith = || {
        watcher(
            "Hunt",
            Trigger::AnyOf(vec![
                Trigger::OneOrMore(EventFilter::new(EventKind::Fought).object(mine())),
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Blocks).with(EventPredicate::BecameBlocked(mine())),
                ),
            ]),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
    };
    let ambush = instant(
        "Ambush",
        any_creature(),
        Effect::seq(vec![
            Effect::create_tokens(soldier(), 1).named("created"),
            Effect::PutIntoCombatBlocking {
                what: Objects::named("created"),
                attacker: Objects::Target(0),
            },
        ]),
    );
    let curtain = instant(
        "Curtain",
        any_creature(),
        Effect::BecomeBlocked(Objects::Target(0)),
    );
    let duel = instant(
        "Duel",
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::creature()),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, neyith())
        .permanent(P1, neyith())
        .permanent(P0, creature("Left", 1, 9))
        .permanent(P0, creature("Middle", 1, 9))
        .permanent(P0, creature("Right", 1, 9))
        .permanent(P1, creature("Guard", 1, 9))
        .permanent(P1, creature("Other Guard", 1, 9))
        .permanent(P1, creature("Third Guard", 1, 9))
        .card_in_hand(P1, ambush)
        .card_in_hand(P1, curtain)
        .card_in_hand(P1, duel)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let [left, middle, right] = ["Left", "Middle", "Right"].map(|n| named(&s, P0, n));
    let guards = ["Guard", "Other Guard", "Third Guard"].map(|n| named(&s, P1, n));
    let s = to_blockers(&attack(&s, P0, &[left, middle, right], P1));
    // Two attackers blocked, one of them twice: one trigger, of P0's.
    let s = declare_blocks(
        &s,
        &[(guards[0], left), (guards[1], left), (guards[2], middle)],
    );
    assert_eq!(abilities_on_stack(&s), 1, "once for both");
    assert_eq!(s.stack[0].controller, P0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "two creatures became blocked");
    // One already blocked is blocked by one more: no trigger.
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Ambush", vec![target(left)]);
    assert_eq!(abilities_on_stack(&s), 0, "it was already blocked");
    // An effect blocks the last one: it triggers.
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Curtain", vec![target(right)]);
    assert_eq!(abilities_on_stack(&s), 1);
    let s = resolve_top(&s);
    // A fight: each player's triggers, for the creature that's theirs.
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Duel", vec![target(guards[0]), target(left)]);
    assert_eq!(abilities_on_stack(&s), 2);
}

/// Rule 508.7: "those creatures are now attacking that player", for a
/// chosen player and any number of attacking creatures their opponents
/// control. 508.7a: a creature stays blocked, and hasn't attacked again.
#[test]
fn rule_508_7_those_creatures_are_now_attacking_that_player() {
    let portal = instant(
        "Portal",
        vec![
            TargetSpec::player(),
            TargetSpec::object(ObjectFilter::creature().attacking().with(Predicate::Not(
                Box::new(Predicate::Controller(ControllerFilter::TargetPlayer(0))),
            )))
            .any_number(),
        ],
        Effect::NowAttackingPlayer {
            what: Objects::EachTarget,
            player: PlayerRef::Target(0),
        },
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Left", 2, 2))
        .permanent(P0, creature("Middle", 3, 3))
        .permanent(P0, creature("Right", 1, 1))
        .permanent(
            P0,
            watcher(
                "Horn",
                Trigger::attacks(ObjectFilter::creature()),
                Effect::gain_life(1),
            ),
        )
        .permanent(P1, test_jace())
        .permanent(P1, creature("Guard", 0, 9))
        .card_in_hand(P1, portal)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let [left, middle, right] = ["Left", "Middle", "Right"].map(|n| named(&s, P0, n));
    let (jace, guard) = (named(&s, P1, "Test Jace"), named(&s, P1, "Guard"));
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            [left, middle, right]
                .map(|attacker| AttackDeclaration {
                    attacker,
                    target: AttackTarget::Planeswalker(jace),
                })
                .to_vec(),
        )
        .build(),
    );
    let s = to_blockers(&s);
    assert_eq!(s.player(P0).life, 23);
    let s = declare_blocks(&s, &[(guard, left)]);
    let s = act(&s, GameAction::pass(P0));
    // The attacking player's opponents control no attacking creatures.
    let card = s.find_in_hand_named(P1, "Portal").unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            card,
            vec![Target::Player(P0), target(left)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_named(
        &s,
        P1,
        "Portal",
        vec![Target::Player(P1), target(left), target(middle)],
    );
    let attacks = |id: ObjectId| s.object(id).unwrap().attacking;
    assert_eq!(attacks(left), Some(AttackTarget::Player(P1)));
    assert_eq!(attacks(middle), Some(AttackTarget::Player(P1)));
    assert_eq!(attacks(right), Some(AttackTarget::Planeswalker(jace)));
    assert!(s.object(left).unwrap().blocked, "it stays blocked");
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17, "only the unblocked one's damage");
    assert_eq!(s.player(P0).life, 23, "none attacked again");
}

/// Rule 508.7a: a blocked creature whose attack is reselected stays
/// blocked.
#[test]
fn rule_508_7a_a_reselected_creature_stays_blocked() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P1, test_jace())
        .permanent(P1, creature("Guard", 0, 9))
        .card_in_hand(
            P0,
            instant(
                "Portal",
                any_creature(),
                Effect::ReselectAttacked(Objects::Target(0)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (raider, guard) = (named(&s, P0, "Raider"), named(&s, P1, "Guard"));
    let s = to_blockers(&attack(&s, P0, &[raider], P1));
    let s = declare_blocks(&s, &[(guard, raider)]);
    let s = cast_named(&s, P0, "Portal", vec![target(raider)]);
    let s = option(&s, P0, 0);
    assert!(s.object(raider).unwrap().blocked);
}

// ----- 510: combat damage ----------------------------------------------------

/// A creature that can block any number of creatures.
fn hydra(name: &str, power: i32, toughness: i32) -> CardDefinition {
    creature(name, power, toughness).with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAnyNumber,
    }))
}

/// Rule 510.1: the active player announces their creatures' damage
/// assignments first, then the defending player theirs.
#[test]
fn rule_510_1_the_active_player_assigns_first() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Big", 4, 4))
        .permanent(P0, creature("Left", 2, 2))
        .permanent(P0, creature("Right", 2, 2))
        .permanent(P1, creature("Guard", 1, 3))
        .permanent(P1, creature("Other Guard", 1, 3))
        .permanent(P1, hydra("Hydra", 3, 6))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (big, left, right) = (
        named(&s, P0, "Big"),
        named(&s, P0, "Left"),
        named(&s, P0, "Right"),
    );
    let (g1, g2, hydra) = (
        named(&s, P1, "Guard"),
        named(&s, P1, "Other Guard"),
        named(&s, P1, "Hydra"),
    );
    let s = to_blockers(&attack(&s, P0, &[big, left, right], P1));
    let s = declare_blocks(&s, &[(g1, big), (g2, big), (hydra, left), (hydra, right)]);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage {
        player, attacker, ..
    }) = s.pending.clone()
    else {
        panic!("expected an assignment, got {:?}", s.pending);
    };
    assert_eq!((player, attacker), (P0, big));
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: target(g1),
                    amount: 3,
                },
                DamageAssignment {
                    target: target(g2),
                    amount: 1,
                },
            ],
        },
    );
    let Some(Decision::AssignCombatDamage {
        player, attacker, ..
    }) = s.pending.clone()
    else {
        panic!("expected an assignment, got {:?}", s.pending);
    };
    assert_eq!((player, attacker), (P1, hydra));
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P1,
            assignment: vec![
                DamageAssignment {
                    target: target(left),
                    amount: 2,
                },
                DamageAssignment {
                    target: target(right),
                    amount: 1,
                },
            ],
        },
    );
    assert!(s.object(left).is_none_or(|o| !o.is_on_battlefield()));
    assert_eq!(s.object(right).unwrap().damage, 1);
    assert!(s.object(g1).is_none_or(|o| !o.is_on_battlefield()));
    assert_eq!(s.object(g2).unwrap().damage, 1);
}

/// Rule 510.1e: an illegal damage assignment is refused and the game goes
/// back to before it: the same player is asked again.
#[test]
fn rule_510_1e_an_illegal_assignment_is_undone() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Big", 4, 4))
        .permanent(P1, creature("Guard", 1, 3))
        .permanent(P1, creature("Other Guard", 1, 3))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let big = named(&s, P0, "Big");
    let (g1, g2) = (named(&s, P1, "Guard"), named(&s, P1, "Other Guard"));
    let s = to_blockers(&attack(&s, P0, &[big], P1));
    let s = declare_blocks(&s, &[(g1, big), (g2, big)]);
    let s = advance_until(&s, |s| s.pending.is_some());
    let wrong = |amounts: [u32; 2]| GameAction::AssignCombatDamage {
        player: P0,
        assignment: vec![
            DamageAssignment {
                target: target(g1),
                amount: amounts[0],
            },
            DamageAssignment {
                target: target(g2),
                amount: amounts[1],
            },
        ],
    };
    // Too little, too much, and to the player (no trample).
    assert!(apply(&s, wrong([1, 1]), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, wrong([3, 3]), &ApplyFlags::NONE).is_err());
    let to_player = GameAction::AssignCombatDamage {
        player: P0,
        assignment: vec![DamageAssignment {
            target: Target::Player(P1),
            amount: 4,
        }],
    };
    assert!(apply(&s, to_player, &ApplyFlags::NONE).is_err());
    let s = act(&s, wrong([0, 4]));
    assert_eq!(s.object(g1).unwrap().damage, 0);
}

/// Rules 510.1e / 702.19b: whether a trampler has assigned lethal damage to
/// its blocker counts damage the other creatures assign to that blocker in
/// the same step: a blocker with 3 toughness blocking a 2/2 and a 4/4
/// trampler needs only 1 from the trampler, which may assign 3 to the
/// player.
#[test]
fn rule_510_1e_lethal_counts_damage_other_creatures_assign() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Small", 2, 2))
        .permanent(
            P0,
            creature("Stomper", 4, 4).with_keywords(&[Keyword::Trample]),
        )
        .permanent(P1, hydra("Hydra", 0, 3))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (small, stomper) = (named(&s, P0, "Small"), named(&s, P0, "Stomper"));
    let hydra = named(&s, P1, "Hydra");
    let s = to_blockers(&attack(&s, P0, &[small, stomper], P1));
    let s = declare_blocks(&s, &[(hydra, small), (hydra, stomper)]);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage { attacker, .. }) = s.pending.clone() else {
        panic!("expected an assignment, got {:?}", s.pending);
    };
    assert_eq!(attacker, stomper);
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: target(hydra),
                    amount: 1,
                },
                DamageAssignment {
                    target: Target::Player(P1),
                    amount: 3,
                },
            ],
        },
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(hydra).is_none_or(|o| !o.is_on_battlefield()));
}

/// Rule 510.3a: abilities that triggered on combat damage go on the stack
/// before the active player gets priority, in APNAP order.
#[test]
fn rule_510_3a_damage_triggers_go_on_the_stack_in_apnap_order() {
    let dealt = |name: &str, power: i32, toughness: i32| {
        creature(name, power, toughness).with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Anything,
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever this creature deals damage, you gain 1 life."),
        )
    };
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, dealt("Raider", 2, 2))
        .permanent(P1, dealt("Guard", 1, 4))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let guard = named(&s, P1, "Guard");
    let s = to_blockers(&attack(&s, P0, &[raider], P1));
    let s = declare_blocks(&s, &[(guard, raider)]);
    let s = to_step(&s, Step::CombatDamage);
    assert_eq!(s.priority, Some(P0));
    let controllers: Vec<PlayerId> = s.stack.iter().map(|e| e.controller).collect();
    assert_eq!(controllers, [P0, P1]);
}

// ----- 603: handling triggered abilities -------------------------------------

/// An instant costing {0} that does nothing.
fn nothing(name: &str) -> CardDefinition {
    instant(name, vec![], Effect::Sequence(vec![]))
}

/// "Whenever you cast a spell, `effect`" with these targets.
fn on_cast(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::triggered(Trigger::you_cast(ObjectFilter::spell()), targets, effect)
            .with_text("Whenever you cast a spell, do it."),
    )
}

fn cast_held(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap()
}

/// Rule 603.1: a "whenever" ability triggers each time its event happens;
/// an "at" ability at the beginning of its step.
#[test]
fn rule_603_1_whenever_and_at() {
    let s = Scenario::new()
        .turn(1)
        .active_player(P1)
        .step(Step::End)
        .permanent(P0, on_cast("Echo", vec![], Effect::gain_life(1)))
        .permanent(
            P0,
            watcher("Dawn", Trigger::your_upkeep(), Effect::gain_life(1)),
        )
        .card_in_hand(P0, nothing("First"))
        .card_in_hand(P0, nothing("Second"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_held(&s, P0, "First", vec![]);
    let s = cast_held(&s, P0, "Second", vec![]);
    assert_eq!(abilities_on_stack(&s), 2, "once for each spell");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 22);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!(abilities_on_stack(&s), 1, "at the beginning of P0's upkeep");
}

/// Rule 603.1a: a limit on what a triggered ability may target is checked
/// as its target is chosen and again as it resolves.
#[test]
fn rule_603_1a_a_target_limit_applies_on_the_stack() {
    let s = Scenario::new()
        .permanent(
            P0,
            on_cast(
                "Snare",
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .permanent(P1, creature("Sleeper", 2, 2))
        .permanent_tapped(P1, creature("Tired", 2, 2))
        .card_in_hand(
            P1,
            instant("Wake", any_creature(), Effect::Untap(Objects::Target(0))),
        )
        .card_in_hand(P0, nothing("Spark"))
        .build();
    let (sleeper, tired) = (named(&s, P1, "Sleeper"), named(&s, P1, "Tired"));
    let s = cast_held(&s, P0, "Spark", vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let untapped = GameAction::ChooseTargets {
        player: P0,
        targets: vec![target(sleeper)],
    };
    assert!(apply(&s, untapped, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![target(tired)]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Wake", vec![target(tired)]);
    let s = resolve_top(&s);
    assert!(
        s.object(tired).unwrap().is_on_battlefield(),
        "no longer a legal target"
    );
}

/// Rule 603.2a: triggered abilities trigger even when abilities can't be
/// activated: an effect stopping a permanent's activated abilities doesn't
/// stop its triggered ones.
#[test]
fn rule_603_2a_triggers_when_activating_is_forbidden() {
    let sentinel = creature("Sentinel", 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature dies, you gain 1 life."),
        )
        .with_ability(
            Ability::activated(vec![], vec![], Effect::gain_life(5))
                .with_text("{0}: You gain 5 life."),
        );
    let s = Scenario::new()
        .permanent(P0, sentinel)
        .permanent(P1, creature("Victim", 2, 2))
        .card_in_hand(
            P0,
            instant(
                "Silence",
                any_creature(),
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::abilities_cant_be_activated(),
                ),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Unmake",
                any_creature(),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let (sentinel, victim) = (named(&s, P0, "Sentinel"), named(&s, P1, "Victim"));
    let s = cast_named(&s, P0, "Silence", vec![target(sentinel)]);
    let index = ability_index(&s, sentinel, "5 life");
    assert!(activate(&s, P0, sentinel, index, vec![], Payment::default()).is_err());
    let s = cast_named(&s, P0, "Unmake", vec![target(victim)]);
    assert_eq!(abilities_on_stack(&s), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// A card with "when you discard this card, you gain 1 life"; with
/// `hidden`, also "if this would be put into a graveyard from anywhere,
/// shuffle it into its owner's library instead".
fn discard_payoff(name: &str, hidden: bool) -> CardDefinition {
    let card = CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{1}")
        .spell(vec![], Effect::Sequence(vec![]))
        .with_ability(
            Ability::triggered(Trigger::DiscardThis, vec![], Effect::gain_life(1))
                .with_text("When you discard this card, you gain 1 life."),
        );
    if hidden {
        card.with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::ShuffleIntoLibrary,
        }))
    } else {
        card
    }
}

/// Rule 603.2f: an ability whose object is never visible to all players
/// doesn't trigger: a card discarded into a library instead of a graveyard
/// doesn't trigger its "when you discard this card" ability.
#[test]
fn rule_603_2f_no_trigger_from_an_object_never_visible() {
    for (hidden, life) in [(false, 22), (true, 21)] {
        let s = Scenario::new()
            .permanent(P0, discarder())
            .card_in_hand(P0, discard_payoff("Payoff", hidden))
            .build();
        let card = s.find_in_hand_named(P0, "Payoff").unwrap();
        let s = discard_for_life(&s, card);
        let s = advance_until(&s, |s| s.stack.is_empty());
        assert_eq!(s.player(P0).life, life, "hidden: {hidden}");
    }
}

/// Rule 603.2g: a prevented or replaced event triggers nothing: damage
/// that was prevented doesn't trigger "whenever this is dealt damage", and
/// a creature exiled instead of dying doesn't trigger "whenever a creature
/// dies".
#[test]
fn rule_603_2g_prevented_or_replaced_events_dont_trigger() {
    let tender = creature("Tender", 2, 4).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever this creature is dealt damage, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, tender)
        .permanent(P1, creature("Victim", 2, 2))
        .permanent(
            P0,
            watcher(
                "Mourner",
                Trigger::dies(ObjectFilter::creature()),
                Effect::gain_life(5),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Shield",
                any_creature(),
                DamageShield::to(DamageTo::Target(0))
                    .next(Amount::Fixed(3))
                    .effect(),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Banish",
                any_creature(),
                Effect::exile_instead_of_dying(Objects::Target(0)),
            ),
        )
        .card_in_hand(P0, instant("Zap", any_creature(), Effect::damage(2, 0)))
        .card_in_hand(
            P0,
            instant(
                "Unmake",
                any_creature(),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let (tender, victim) = (named(&s, P0, "Tender"), named(&s, P1, "Victim"));
    let s = cast_named(&s, P0, "Shield", vec![target(tender)]);
    let s = cast_named(&s, P0, "Zap", vec![target(tender)]);
    assert_eq!(s.object(tender).unwrap().damage, 0);
    assert!(s.stack.is_empty(), "the prevented damage triggered nothing");
    let s = cast_named(&s, P0, "Banish", vec![target(victim)]);
    let s = cast_named(&s, P0, "Unmake", vec![target(victim)]);
    assert!(s.stack.is_empty(), "exiled instead of dying");
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 603.3: an ability that triggers while a spell resolves waits until
/// a player would receive priority, then goes on the stack on top as an
/// ability (not a card) under its controller's control.
#[test]
fn rule_603_3_triggers_go_on_the_stack_when_a_player_would_get_priority() {
    let s = Scenario::new()
        .permanent(P1, creature("Victim", 2, 2))
        .permanent(
            P1,
            watcher(
                "Mourner",
                Trigger::dies(ObjectFilter::creature()),
                Effect::gain_life(1),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Unmake and Draw",
                any_creature(),
                Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
            ),
        )
        .card_in_hand(P0, nothing("Spare"))
        .unknown_library(P0, 5)
        .build();
    let victim = named(&s, P1, "Victim");
    let s = cast_held(&s, P0, "Spare", vec![]);
    let s = cast_held(&s, P0, "Unmake and Draw", vec![target(victim)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "the whole spell resolved first");
    assert_eq!(s.stack.len(), 2, "the trigger above the other spell");
    let top = s.stack.last().unwrap();
    assert_eq!(top.controller, P1);
    assert!(matches!(top.source, StackSource::Ability { .. }));
    assert_eq!(s.priority, Some(P0));
}

/// Rule 603.3c: a modal triggered ability's mode is chosen as it's put on
/// the stack; a mode with no legal targets can't be chosen, and with no
/// mode it could have, the ability is removed from the stack.
#[test]
fn rule_603_3c_a_modal_trigger_chooses_its_mode_on_the_stack() {
    let modal = |name: &str, second: (Vec<TargetSpec>, Effect)| {
        CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}")
            .with_ability(
                Ability::triggered_modal(
                    Trigger::you_cast(ObjectFilter::spell()),
                    None,
                    vec![
                        (
                            vec![TargetSpec::object(
                                ObjectFilter::creature().opponent_controls(),
                            )],
                            Effect::Destroy(Objects::Target(0)),
                        ),
                        second,
                    ],
                    false,
                )
                .with_text("Whenever you cast a spell, choose one."),
            )
    };
    let s = Scenario::new()
        .permanent(P0, modal("Choice", (vec![], Effect::gain_life(1))))
        .card_in_hand(P0, nothing("Spark"))
        .build();
    let s = cast_held(&s, P0, "Spark", vec![]);
    let Some(Decision::TriggerMode { available, .. }) = s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", s.pending);
    };
    assert_eq!(available, [1], "the destroy mode has no legal target");
    let s = option(&s, P0, 1);
    assert_eq!(abilities_on_stack(&s), 1);

    let s = Scenario::new()
        .permanent(
            P0,
            modal(
                "No Choice",
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .opponent_controls(),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ),
        )
        .card_in_hand(P0, nothing("Spark"))
        .build();
    let s = cast_held(&s, P0, "Spark", vec![]);
    assert!(s.pending.is_none());
    assert_eq!(abilities_on_stack(&s), 0, "no mode: removed");
}

/// Rule 603.5: an optional ("may") trigger goes on the stack whatever its
/// controller intends; the choice is made as it resolves. Rule 117.2e: no
/// player has priority while that choice is made.
#[test]
fn rule_603_5_a_may_trigger_chooses_as_it_resolves() {
    let s = Scenario::new()
        .permanent(
            P0,
            on_cast(
                "Muse",
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            ),
        )
        .card_in_hand(P0, nothing("Spark"))
        .unknown_library(P0, 5)
        .build();
    let s = cast_held(&s, P0, "Spark", vec![]);
    assert_eq!(abilities_on_stack(&s), 1, "on the stack regardless");
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() else {
        panic!("expected the may choice, got {:?}", s.pending);
    };
    assert_eq!(player, P0);
    assert_eq!(s.priority, None, "117.2e: nobody has priority");
    assert!(apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).is_err());
    let s = option(&s, P0, 0);
    assert!(s.player(P0).hand.is_empty(), "declined");
}

/// Rule 603.7d: a delayed triggered ability created by a spell has that
/// spell as its source, and is controlled by the player who controlled
/// the spell as it resolved (here the nonactive player).
#[test]
fn rule_603_7d_a_spells_delayed_trigger() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .card_in_hand(
            P1,
            instant(
                "Later",
                vec![],
                Effect::delayed(
                    mtg_engine::state::DelayedAt::NextEndStep,
                    Effect::gain_life(2),
                ),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Later", vec![]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let entry = s.stack.last().unwrap();
    assert_eq!(entry.controller, P1);
    let StackSource::Ability { source_name, .. } = &entry.source else {
        panic!("expected an ability");
    };
    assert_eq!(source_name, "Later");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 22);
}

// ----- 608: resolving spells and abilities -----------------------------------

/// Rules 608.2 / 608.2a: an intervening "if" is checked again first as
/// the ability resolves; false then, it's removed and does nothing.
#[test]
fn rule_608_2a_the_intervening_if_is_checked_on_resolution() {
    let thrive = CardDefinition::enchantment(OracleId::new("test-thrive"), "Thrive", "{0}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::Controller),
                    n: 21,
                },
                vec![],
                Effect::gain_life(5),
            )
            .with_text(
                "At the beginning of your upkeep, if you have 21 or more life, you gain 5 life.",
            ),
        );
    let bleed = instant(
        "Bleed",
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .turn(1)
        .active_player(P1)
        .step(Step::End)
        .life(P0, 21)
        .permanent(P0, thrive)
        .card_in_hand(P0, bleed)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!(abilities_on_stack(&s), 1, "it triggered at 21 life");
    let s = cast_named(&s, P0, "Bleed", vec![]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20, "removed, did nothing");
}

/// Rule 608.2i: an effect that only looks back at what happened counts
/// objects that have since left the zone they were in: creatures that died
/// this turn and were then exiled from the graveyard still count.
#[test]
fn rule_608_2i_looking_back_doesnt_need_the_objects_still_there() {
    let s = Scenario::new()
        .permanent(P1, creature("Victim", 2, 2))
        .permanent(P1, creature("Other Victim", 2, 2))
        .card_in_hand(
            P0,
            instant(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Purge",
                vec![],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Remember",
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::creatures_died_this_turn(),
                },
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Wrath", vec![]);
    let s = cast_named(&s, P0, "Purge", vec![]);
    assert!(s.player(P1).graveyard.is_empty());
    let s = cast_named(&s, P0, "Remember", vec![]);
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 608.2k: an effect still affects the untargeted object its trigger
/// condition referred to even if that object's characteristics changed: a
/// creature that entered with power 2 or less is destroyed though pumped
/// in response.
#[test]
fn rule_608_2k_the_triggering_object_is_affected_though_changed() {
    let trap = watcher(
        "Trap",
        Trigger::enters(ObjectFilter::creature().max_power(2)),
        Effect::Destroy(Objects::Triggering),
    );
    let s = Scenario::new()
        .permanent(P1, trap)
        .card_in_hand(P0, creature("Cub", 2, 2))
        .card_in_hand(P0, instant("Pump", any_creature(), Effect::pump(0, 3, 3)))
        .build();
    let s = cast_named(&s, P0, "Cub", vec![]);
    let cub = named(&s, P0, "Cub");
    assert_eq!(abilities_on_stack(&s), 1);
    let s = cast_named(&s, P0, "Pump", vec![target(cub)]);
    assert_eq!(s.power(cub), Some(5));
    let s = resolve_top(&s);
    assert!(s.object(cub).is_none_or(|o| !o.is_on_battlefield()));
}

/// Rule 608.2m: a spell that leaves the stack while it resolves still
/// resolves fully: one that shuffles itself into its owner's library, then
/// draws a card.
#[test]
fn rule_608_2m_a_spell_leaving_the_stack_resolves_fully() {
    let beacon = CardDefinition::sorcery(OracleId::new("test-beacon"), "Beacon", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
            Effect::draw(1),
            Effect::gain_life(1),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, beacon)
        .unknown_library(P0, 5)
        .build();
    let s = cast_named(&s, P0, "Beacon", vec![]);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 5, "shuffled in, one drawn");
}

/// Rules 608.3 / 608.3a: a permanent spell with no targets enters under
/// its controller's control; 608.3c: an Aura spell enters attached to its
/// target; 608.3b / 608.3e: one whose target became illegal doesn't
/// resolve and goes to its owner's graveyard.
#[test]
fn rule_608_3_resolving_permanent_spells() {
    let s = Scenario::new()
        .permanent(P1, creature("Victim", 2, 2))
        .permanent(P1, creature("Other Victim", 2, 2))
        .hand(P0, &[PACIFISM, PACIFISM])
        .card_in_hand(P0, creature("Cub", 2, 2))
        .card_in_hand(
            P1,
            instant(
                "Unmake",
                any_creature(),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let (victim, other) = (named(&s, P1, "Victim"), named(&s, P1, "Other Victim"));
    let s = cast_named(&s, P0, "Cub", vec![]);
    assert_eq!(s.object(named(&s, P0, "Cub")).unwrap().controller, P0);
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![target(victim)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(victim));
    let s = cast(&s, P0, &PACIFISM, vec![target(other)], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Unmake", vec![target(other)]);
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &PACIFISM).len(), 1);
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
}

// ----- 117: timing and priority ----------------------------------------------

/// Rule 117.1b: a player may activate an activated ability any time they
/// have priority: the nonactive player, in the active player's upkeep,
/// with a spell on the stack.
#[test]
fn rule_117_1b_activating_with_priority() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .permanent(P1, free_effect("Fount", vec![], Effect::gain_life(1)))
        .card_in_hand(P0, nothing("Spark"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast_held(&s, P0, "Spark", vec![]);
    let s = act(&s, GameAction::pass(P0));
    let fount = named(&s, P1, "Fount");
    let s = activate(&s, P1, fount, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.priority, Some(P1), "the activating player gets priority");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 21);
    assert_eq!(s.stack.len(), 1, "the spell still waits");
}

/// Rules 117.1c / 116.2 / 116.2a / 116.2k: two of the special actions,
/// playing a land and plotting, only on your own turn with the stack
/// empty, neither on an opponent's turn;
/// 702.170a (and plot's "plot only as a sorcery") narrows 116.2k's "during
/// their own turn" to a main phase.
#[test]
fn rule_117_1c_special_action_timing() {
    let plotter = CardDefinition::sorcery(OracleId::new("test-plotter"), "Plotter", "{3}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(Ability::plot("{0}"));
    let build = |step: Step, active: PlayerId| {
        Scenario::new()
            .turn(2)
            .active_player(active)
            .step(step)
            .hand(P0, &[FOREST])
            .card_in_hand(P0, plotter.clone())
            .card_in_hand(P0, nothing("Spark"))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let land = |s: &GameState| {
        let card = s.find_in_hand(P0, &FOREST).unwrap();
        apply(
            s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE,
        )
    };
    let plot = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Plotter").unwrap();
        apply(
            s,
            GameAction::plot(P0, card)
                .payment(Payment::default())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // The upkeep of P0's turn: neither.
    let s = build(Step::Upkeep, P0);
    assert!(land(&s).is_err());
    assert!(plot(&s).is_err());
    // With a spell on the stack in the main phase: neither.
    let s = build(Step::PrecombatMain, P0);
    let held = cast_held(&s, P0, "Spark", vec![]);
    assert!(land(&held).is_err());
    assert!(plot(&held).is_err());
    assert!(land(&s).is_ok());
    assert!(plot(&s).is_ok());
    // P1's turn, with P0 holding priority: neither.
    let s = build(Step::PrecombatMain, P1);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    assert!(land(&s).is_err());
    assert!(plot(&s).is_err());
}

/// Rules 116.1 / 116.3: a special action doesn't use the stack, and the
/// player who took it receives priority afterward.
#[test]
fn rule_116_3_priority_after_a_special_action() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
    assert_eq!(s.priority, Some(P0));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Rules 117.2 / 117.2a: an ability that triggers while an ability is
/// being activated (a creature sacrificed to pay its cost dies) goes on the
/// stack once the activation is done, above it, before anyone gets
/// priority.
#[test]
fn rule_117_2a_a_trigger_during_activation() {
    let martyr = creature("Martyr", 1, 1).with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(1))
            .with_text("Sacrifice this creature: You gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, martyr)
        .permanent(
            P0,
            watcher(
                "Mourner",
                Trigger::dies(ObjectFilter::creature()),
                Effect::gain_life(2),
            ),
        )
        .build();
    let martyr = named(&s, P0, "Martyr");
    let s = activate(&s, P0, martyr, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let StackSource::Ability { source_name, .. } = &s.stack[1].source else {
        panic!("expected an ability on top");
    };
    assert_eq!(source_name, "Mourner", "the trigger is on top");
    assert_eq!(s.priority, Some(P0));
}

/// Rule 117.2b: static abilities apply without priority, even partway
/// through a resolution: a token created by the first instruction already
/// has the anthem's bonus when the second looks at it.
#[test]
fn rule_117_2b_statics_apply_during_resolution() {
    let anthem =
        CardDefinition::enchantment(OracleId::new("test-anthem"), "Anthem", "{0}").with_ability(
            Ability::anthem(ObjectFilter::creature().you_control(), 1, 1),
        );
    let s = Scenario::new()
        .permanent(P0, anthem)
        .card_in_hand(
            P0,
            instant(
                "Muster and Cull",
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(soldier(), 1),
                    Effect::Destroy(Objects::Matching(ObjectFilter::creature().max_power(1))),
                ]),
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Muster and Cull", vec![]);
    assert!(s.permanents().any(|o| o.card.name == "Soldier Token"));
}

/// Rules 117.2c / 117.3 / 117.3a: the draw step's turn-based draw and the
/// beginning-of-step triggers come before the active player receives
/// priority; no player receives priority in the untap step.
#[test]
fn rule_117_3a_priority_at_the_beginning_of_a_step() {
    let s = Scenario::new()
        .turn(1)
        .active_player(P1)
        .step(Step::End)
        .permanent(
            P0,
            watcher(
                "Dawn",
                Trigger::step_begins(Step::Draw, Who::You),
                Effect::gain_life(1),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mut s = act(&s, GameAction::pass(P1));
    let mut steps = vec![];
    for _ in 0..20 {
        steps.push(s.turn.step);
        if s.turn.step == Step::Draw {
            break;
        }
        let p = s.priority.expect("someone has priority");
        s = act(&s, GameAction::pass(p));
    }
    assert!(!steps.contains(&Step::Untap), "{steps:?}");
    assert_eq!(s.priority, Some(P0));
    assert_eq!(s.player(P0).hand.len(), 1, "the draw came first");
    assert_eq!(abilities_on_stack(&s), 1, "and the trigger is on the stack");
}

/// Rules 117.2d / 117.5: before a player gets priority, state-based actions
/// are performed repeatedly until none apply, then triggers go on the
/// stack: a lord dying makes another creature die in a second check, and
/// both deaths' triggers are waiting when the player gets priority.
#[test]
fn rule_117_5_state_based_actions_repeat_before_priority() {
    let lord = creature("Lord", 0, 1).with_ability(Ability::anthem(
        ObjectFilter::creature().you_control().other(),
        0,
        1,
    ));
    let s = Scenario::new()
        .permanent(P1, lord)
        .permanent(P1, creature("Frail", 1, 0))
        .permanent(
            P0,
            watcher(
                "Mourner",
                Trigger::dies(ObjectFilter::creature()),
                Effect::gain_life(1),
            ),
        )
        .card_in_hand(
            P0,
            instant("Wither", any_creature(), Effect::pump(0, 0, -1)),
        )
        .build();
    let lord = named(&s, P1, "Lord");
    assert!(s.find_on_battlefield_named(P1, "Frail").is_some());
    let s = cast_named(&s, P0, "Wither", vec![target(lord)]);
    assert!(s.find_on_battlefield_named(P1, "Lord").is_none());
    assert!(s.find_on_battlefield_named(P1, "Frail").is_none());
    assert_eq!(abilities_on_stack(&s), 2);
    assert_eq!(s.priority, Some(P0));
}

// ----- Further edge cases ----------------------------------------------------

/// Rule 603.8: a state trigger triggers once while its condition holds and
/// not again while on the stack, however often players get priority; once
/// it has resolved, it triggers again if the condition still holds.
#[test]
fn rule_603_8_a_state_trigger_triggers_again_after_resolving() {
    let low = CardDefinition::enchantment(OracleId::new("test-low"), "Low Tide", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::Controller),
                    n: 6,
                }))),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("When you have 5 or less life, you gain 1 life."),
        );
    let s = Scenario::new()
        .life(P0, 3)
        .permanent(P0, low)
        .card_in_hand(P0, nothing("Spark"))
        .build();
    let s = cast_held(&s, P0, "Spark", vec![]);
    assert_eq!(abilities_on_stack(&s), 1, "the condition holds");
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(abilities_on_stack(&s), 1, "not again while it waits");
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.player(P0).life, 4);
    assert_eq!(abilities_on_stack(&s), 1, "again once it has resolved");
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 6, "until the condition is false");
}

/// Rule 603.7c: a delayed triggered ability triggers only once, the next
/// time its event happens: "at the beginning of the next upkeep" in the
/// next upkeep, not the one after.
#[test]
fn rule_603_7c_a_delayed_trigger_triggers_once() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .permanent(
            P0,
            free_effect(
                "Hourglass",
                vec![],
                Effect::delayed(
                    mtg_engine::state::DelayedAt::NextUpkeep,
                    Effect::gain_life(1),
                ),
            ),
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = use_named(&s, P0, "Hourglass", vec![]);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(abilities_on_stack(&s), 1, "P1's upkeep, the next one");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).life, 21, "only once");
    assert!(s.delayed_triggers.is_empty());
}

/// A Siege battle (defense 3).
fn test_siege(name: &str) -> CardDefinition {
    CardDefinition::battle(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Siege"],
        3,
    )
}

/// "Battles are 3/3 creatures in addition to their other types."
fn battles_are_creatures() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-animate"), "Animate Battles", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Battle),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((3, 3)),
                ..Default::default()
            },
        }))
}

/// Rules 506.3f / 506.3g: a battle that's also a creature never becomes an
/// attacking or blocking creature: not when an effect puts it into combat,
/// nor when it's put onto the battlefield attacking.
#[test]
fn rule_506_3g_a_battle_never_becomes_an_attacking_or_blocking_creature() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, battles_are_creatures())
        .permanent(P0, creature("Raider", 2, 2))
        .permanent(P0, test_siege("Our Siege"))
        .permanent(P1, test_siege("Their Siege"))
        .card_in_hand(P0, test_siege("Hand Siege"))
        .permanent(
            P0,
            free_effect(
                "Charge",
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::PutIntoCombatAttacking(Objects::Target(0)),
            ),
        )
        .permanent(
            P0,
            free_effect(
                "Muster",
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .you_own()
                                .with_type(CardType::Battle),
                        ),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }
                    .named("entered"),
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]),
            ),
        )
        .card_in_hand(
            P1,
            instant(
                "Ambush",
                vec![
                    TargetSpec::object(ObjectFilter::permanent()),
                    TargetSpec::object(ObjectFilter::creature().attacking()),
                ],
                Effect::PutIntoCombatBlocking {
                    what: Objects::Target(0),
                    attacker: Objects::Target(1),
                },
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let ours = named(&s, P0, "Our Siege");
    let theirs = named(&s, P1, "Their Siege");
    assert!(s.is_creature(ours) && s.is_creature(theirs));
    let s = attack(&s, P0, &[raider], P1);
    let s = use_named(&s, P0, "Charge", vec![target(ours)]);
    assert_eq!(s.object(ours).unwrap().attacking, None, "506.3g");
    let s = use_named(&s, P0, "Muster", vec![]);
    let entered = named(&s, P0, "Hand Siege");
    assert_eq!(s.object(entered).unwrap().attacking, None, "506.3f");
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Ambush", vec![target(theirs), target(raider)]);
    assert!(!s.object(theirs).unwrap().is_blocking(), "506.3g");
    assert!(!s.object(raider).unwrap().blocked);
}

/// Rules 509.3c / 608.2h / 510.1d: "whenever this creature becomes blocked,
/// each creature blocking it gets -1/-1": once it has left the battlefield
/// before the ability resolves, "it" is the creature as it last existed,
/// and the creatures that were blocking it (still blocking creatures,
/// blocking no creature) get -1/-1.
#[test]
fn rule_509_3c_each_creature_blocking_it_after_it_left() {
    let wight = CardDefinition::creature(
        OracleId::new("test-Wight"),
        "Wight",
        "{0}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("Whenever it happens, do it."),
    );
    let bounce = instant(
        "Bounce",
        any_creature(),
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, wight)
        .card_in_hand(P0, bounce)
        .permanent(P1, creature("Guard", 2, 2))
        .permanent(P1, creature("Other Guard", 2, 2))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wight = named(&s, P0, "Wight");
    let guard = named(&s, P1, "Guard");
    let other = named(&s, P1, "Other Guard");
    let s = attack(&s, P0, &[wight], P1);
    let s = to_blockers(&s);
    let s = declare_blocks(&s, &[(guard, wight), (other, wight)]);
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = cast_named(&s, P0, "Bounce", vec![target(wight)]);
    assert!(s.object(wight).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.power(guard), Some(1));
    assert_eq!(s.toughness(other), Some(1));
}

/// Rules 608.2b / 608.2h (Steadfast Armasaur's ruling): "deals damage equal
/// to its toughness to target creature blocking or blocked by it" still
/// resolves once its source has left the battlefield, the target judged
/// against the source as it last existed and the damage its last known
/// toughness — here the source was blocking the target.
#[test]
fn rule_608_2b_blocked_by_it_after_the_source_left() {
    let bulwark = CardDefinition::creature(
        OracleId::new("test-Bulwark"),
        "Bulwark",
        "{0}",
        &["Beast"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::object(
                ObjectFilter::creature().in_combat_with_source(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Do it."),
    );
    let bounce = instant(
        "Bounce",
        any_creature(),
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Raider", 3, 3))
        .permanent(P1, bulwark)
        .card_in_hand(P1, bounce)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let raider = named(&s, P0, "Raider");
    let wall = named(&s, P1, "Bulwark");
    let s = to_blockers(&attack(&s, P0, &[raider], P1));
    let s = declare_blocks(&s, &[(wall, raider)]);
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, wall, 0, vec![target(raider)], Payment::default()).unwrap();
    let s = cast_named(&s, P1, "Bounce", vec![target(wall)]);
    assert!(s.object(wall).is_none());
    assert_eq!(s.stack.len(), 1, "the ability");
    let s = resolve_top(&s);
    assert!(
        s.object(raider).is_none(),
        "3 damage, its last known toughness"
    );
}

/// Rules 603.7c / 608.2h: a delayed triggered ability refers to the objects
/// its creating effect fixed, also inside a filter's description of another
/// object: "at end of combat, destroy all creatures that blocked or were
/// blocked by that creature this turn" (Gaze of the Gorgon) destroys only
/// the target's blocker, not the creatures of another blocking pair.
#[test]
fn rule_603_7c_a_delayed_trigger_keeps_the_target_inside_a_filter() {
    let gaze = instant(
        "Gaze",
        any_creature(),
        Effect::seq(vec![
            Effect::regenerate(Objects::Target(0)),
            Effect::delayed(
                mtg_engine::state::DelayedAt::EndOfCombat,
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().blocked_or_blocked_by_this_turn(
                        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                    ),
                )),
            ),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GIANT_SPIDER, WALL_OF_DENIAL])
        .card_in_hand(P0, gaze)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_DENIAL).unwrap();
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears, giant], P1));
    let s = try_declare_blocks(&s, P1, &[(spider, bears), (wall, giant)]).unwrap();
    let s = cast_named(&s, P0, "Gaze", vec![target(bears)]);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        s.object(spider).is_none(),
        "the target's blocker is destroyed"
    );
    assert!(s.object(wall).is_some(), "another pair's blocker survives");
    assert!(
        s.object(giant).is_some(),
        "another pair's attacker survives"
    );
    assert!(s.object(bears).is_some(), "regenerated");
}

/// Rule 508.7: "reselect which player or permanent target attacking
/// creatures are attacking": each creature's choice is asked for,
/// of the player reselecting, whoever controls the creatures.
#[test]
fn rule_508_7_reselecting_asks_for_each_creature() {
    for chooser in [P0, P1] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Raider", 2, 2))
            .permanent(P0, creature("Marauder", 3, 3))
            .permanent(P1, test_jace())
            .card_in_hand(
                chooser,
                instant(
                    "Portal",
                    vec![
                        TargetSpec::object(ObjectFilter::creature().attacking()),
                        TargetSpec::object(ObjectFilter::creature().attacking()),
                    ],
                    Effect::ReselectAttacked(Objects::EachTarget),
                ),
            )
            .build();
        let both = [named(&s, P0, "Raider"), named(&s, P0, "Marauder")];
        let jace = AttackTarget::Planeswalker(named(&s, P1, "Test Jace"));
        let mut s = attack(&s, P0, &both, P1);
        if chooser == P1 {
            s = act(&s, GameAction::PassPriority { player: P0 });
        }
        s = cast_named(&s, chooser, "Portal", both.map(target).to_vec());
        for id in both {
            let Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::AttackTarget {
                        creatures, options, ..
                    },
            }) = s.pending.clone()
            else {
                panic!("expected a choice of what to attack, got {:?}", s.pending);
            };
            assert_eq!((player, creatures[0]), (chooser, id));
            s = option(
                &s,
                chooser,
                options.iter().position(|o| *o == jace).unwrap(),
            );
        }
        assert!(s.pending.is_none());
        for id in both {
            assert_eq!(s.object(id).unwrap().attacking, Some(jace));
        }
    }
}

/// Rule 509.3e: "whenever a creature becomes blocked by two or more
/// creatures": for each attacker with that many blockers as they're
/// declared, and for one an effect gives its second blocker, but not again
/// for a third.
#[test]
fn rule_509_3e_becomes_blocked_by_two_or_more_creatures() {
    let crowded = watcher(
        "Crowded",
        Trigger::On(EventFilter::new(EventKind::Blocks).with(
            EventPredicate::BecameBlockedByAtLeast(ObjectFilter::creature(), 2),
        )),
        Effect::PutCounters {
            on: Objects::Triggering,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    let ambush = || {
        instant(
            "Ambush",
            any_creature(),
            Effect::seq(vec![
                Effect::create_tokens(soldier(), 1).named("created"),
                Effect::PutIntoCombatBlocking {
                    what: Objects::named("created"),
                    attacker: Objects::Target(0),
                },
            ]),
        )
    };
    let mut position = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, crowded);
    for name in ["Left", "Middle", "Right"] {
        position = position.permanent(P0, creature(name, 1, 9));
    }
    for name in ["A", "B", "C", "D", "E"] {
        position = position.permanent(P1, creature(name, 1, 9));
    }
    let s = position
        .card_in_hand(P1, ambush())
        .card_in_hand(P1, ambush())
        .build();
    let [left, middle, right] = ["Left", "Middle", "Right"].map(|n| named(&s, P0, n));
    let [a, b, c, d, e] = ["A", "B", "C", "D", "E"].map(|n| named(&s, P1, n));
    let s = to_blockers(&attack(&s, P0, &[left, middle, right], P1));
    let s = declare_blocks(
        &s,
        &[(a, left), (b, left), (c, middle), (d, middle), (e, right)],
    );
    assert_eq!(abilities_on_stack(&s), 2, "one each for two of the three");
    let grown = |s: &GameState| {
        [left, middle, right].map(|id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne))
    };
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(grown(&s), [1, 1, 0]);
    let mut s = s;
    for (at, triggers) in [(right, 1), (right, 0)] {
        s = cast_named(
            &act(&s, GameAction::pass(P0)),
            P1,
            "Ambush",
            vec![target(at)],
        );
        assert_eq!(abilities_on_stack(&s), triggers);
        if triggers > 0 {
            s = resolve_top(&s);
        }
    }
    assert_eq!(grown(&s), [1, 1, 1]);
}

/// Rule 508.4: a creature put onto the battlefield attacking under another
/// player's control attacks what that player, not the effect's controller,
/// chooses.
#[test]
fn rule_508_4_the_creatures_controller_chooses_what_it_attacks() {
    let bounty = watcher(
        "Bounty",
        Trigger::attacks(ObjectFilter::creature()),
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::ControllerOf(mtg_engine_core::effect::That::Triggering),
                soldier(),
                Amount::Fixed(1),
            )
            .tapped()
            .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]),
    );
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P0, bounty)
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P1, &[bears], P0));
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::AttackTarget { options, .. },
    }) = &s.pending
    else {
        panic!("what the token attacks: {:?}", s.pending);
    };
    assert_eq!(*player, P1);
    let jace = options
        .iter()
        .position(|o| matches!(o, AttackTarget::Planeswalker(_)))
        .unwrap();
    let s = option(&s, P1, jace);
    let token = s.object(soldier_id(&s)).unwrap();
    assert!(matches!(
        token.attacking,
        Some(AttackTarget::Planeswalker(_))
    ));
    assert_eq!(token.controller, P1);
}
