//! Rules-conformance suite for turn structure (rules 500-514), written from
//! the Comprehensive Rules text: the order of phases and steps, who gets
//! priority in each, what happens as each begins and ends, additional
//! phases, the combat damage steps and the cleanup step. Behaviour already
//! tested elsewhere (`rules_turn_structure`, `rules_untap_step`,
//! `turn_structure`, the combat files) isn't repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::DelayedAt;
use mtg_engine::*;

/// A permanent with a free activated ability doing `effect`.
fn free_effect(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{3}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            effect,
        )
        .with_text("{0}: Do it."),
    )
}

/// A plain creature with `keywords`.
fn creature(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{2}",
        &["Beast"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

/// A creature with "{0}: this creature gains `keyword` until end of turn".
fn gainer(
    name: &str,
    power: i32,
    toughness: i32,
    has: &[Keyword],
    gains: Keyword,
) -> CardDefinition {
    creature(name, power, toughness, has).with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_keyword(Objects::This, gains),
        )
        .with_text("{0}: Gain it."),
    )
}

/// A creature with "{0}: this creature gets +1/+1 until end of turn".
fn pumper(name: &str) -> CardDefinition {
    creature(name, 1, 1, &[]).with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("{0}: Pump it."),
    )
}

/// An artifact: "`trigger`, you gain 1 life."
fn life_trigger(name: &str, trigger: Trigger) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{1}").with_ability(
        Ability::triggered(trigger, vec![], Effect::gain_life(1)).with_text("You gain 1 life."),
    )
}

/// Plays from `s` until `done`, recording each time a player has priority
/// (the step and the player), and passing. The active player attacks P1
/// with `attackers` (by name, on the battlefield) when asked; nobody
/// blocks; combat damage is assigned by default.
fn priority_log(
    s: &GameState,
    attackers: &[&str],
    done: impl Fn(&GameState) -> bool,
) -> (GameState, Vec<(Step, PlayerId)>) {
    let mut s = s.clone();
    let mut log = vec![];
    for _ in 0..400 {
        if done(&s) {
            return (s, log);
        }
        let action = match s.pending.clone() {
            None => {
                let p = s.priority.expect("nobody has priority");
                log.push((s.turn.step, p));
                GameAction::pass(p)
            }
            Some(Decision::DeclareAttackers { player }) => {
                let ids: Vec<ObjectId> = attackers
                    .iter()
                    .filter_map(|n| s.find_on_battlefield_named(player, n))
                    .collect();
                let decl = ids
                    .into_iter()
                    .map(|attacker| AttackDeclaration {
                        attacker,
                        target: AttackTarget::Player(P1),
                    })
                    .collect();
                GameAction::declare_attackers(player, decl).build()
            }
            Some(Decision::DeclareBlockers { player, .. }) => {
                GameAction::declare_blockers(player, vec![]).build()
            }
            Some(d @ Decision::AssignCombatDamage { player, .. }) => {
                GameAction::AssignCombatDamage {
                    player,
                    assignment: default_damage_assignment(&d),
                }
            }
            Some(other) => panic!("unexpected decision {other:?}"),
        };
        s = act(&s, action);
    }
    panic!("never reached the condition");
}

/// P1's end step of turn 1, before P0's turn 2: P0 controls `p0`.
fn before_p0s_turn() -> Scenario {
    Scenario::new()
        .turn(1)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// The priority log of P0's turn 2 (from its untap step to P1's turn).
fn turn_two(s: &GameState, attackers: &[&str]) -> Vec<(Step, PlayerId)> {
    let s = advance_until(s, |s| s.turn.number == 2);
    priority_log(&s, attackers, |s| s.turn.number == 3).1
}

/// Each step's priority, in order: the active player then the other.
fn both_in(steps: &[Step]) -> Vec<(Step, PlayerId)> {
    steps.iter().flat_map(|s| [(*s, P0), (*s, P1)]).collect()
}

/// Rules 500.1 / 501.1 / 505.1 / 506.1 / 512.1: a turn's phases and steps
/// come in order (beginning: untap, upkeep, draw; precombat main; combat:
/// beginning of combat, declare attackers, declare blockers, combat damage,
/// end of combat; postcombat main; ending: end, cleanup). Rules 502.4 /
/// 514.3: nobody gets priority in the untap step or a quiet cleanup step.
/// Rules 503.1 / 504.2 / 505.6 / 507.2 / 508.2 / 509.2 / 510.3 / 511.1 /
/// 513.1 and 500.2 / 117.3d: in each other step the active player gets
/// priority first, then the other player, and the step ends once both pass
/// in succession.
#[test]
fn a_turn_has_its_phases_and_steps_in_order_with_priority_in_each() {
    let s = before_p0s_turn()
        .permanent(P0, creature("Runner", 2, 2, &[]))
        .build();
    assert_eq!(
        turn_two(&s, &["Runner"]),
        both_in(&[
            Step::Upkeep,
            Step::Draw,
            Step::PrecombatMain,
            Step::BeginningOfCombat,
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::CombatDamage,
            Step::EndOfCombat,
            Step::PostcombatMain,
            Step::End,
        ])
    );
}

/// Rules 506.1 / 508.8: with no attackers declared, the declare blockers
/// and combat damage steps are skipped; the declare attackers step itself
/// still happens, and both players get priority in it (508.2).
#[test]
fn no_attackers_skips_blockers_and_damage_but_not_priority_in_declare_attackers() {
    let s = before_p0s_turn()
        .permanent(P0, creature("Runner", 2, 2, &[]))
        .build();
    assert_eq!(
        turn_two(&s, &[]),
        both_in(&[
            Step::Upkeep,
            Step::Draw,
            Step::PrecombatMain,
            Step::BeginningOfCombat,
            Step::DeclareAttackers,
            Step::EndOfCombat,
            Step::PostcombatMain,
            Step::End,
        ])
    );
}

/// Rules 508.2 / 117.3d: after attackers are declared, the active player
/// gets priority, and on passing the defending player gets it, and may
/// cast an instant in the declare attackers step.
#[test]
fn the_defending_player_gets_priority_in_the_declare_attackers_step() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(
        (s.turn.step, s.priority),
        (Step::DeclareAttackers, Some(P0))
    );
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(
        (s.turn.step, s.priority),
        (Step::DeclareAttackers, Some(P1))
    );
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none(), "killed before blockers");
    assert_eq!(s.turn.step, Step::DeclareAttackers);
}

/// Rule 510.4: with a first striker in combat there are two combat damage
/// steps, and both players get priority in each.
#[test]
fn a_first_striker_adds_a_combat_damage_step_with_priority() {
    let s = before_p0s_turn()
        .permanent(P0, creature("Fencer", 2, 2, &[Keyword::FirstStrike]))
        .permanent(P0, creature("Runner", 2, 2, &[]))
        .build();
    let log = turn_two(&s, &["Fencer", "Runner"]);
    let combat: Vec<_> = log
        .into_iter()
        .filter(|(s, _)| {
            matches!(
                s,
                Step::DeclareBlockers | Step::FirstStrikeCombatDamage | Step::CombatDamage
            )
        })
        .collect();
    assert_eq!(
        combat,
        both_in(&[
            Step::DeclareBlockers,
            Step::FirstStrikeCombatDamage,
            Step::CombatDamage
        ])
    );
}

/// Rule 500.2: a step doesn't end when the stack becomes empty: after a
/// spell resolves, the active player gets priority again (117.3b) and both
/// must pass in succession with the stack empty.
#[test]
fn a_step_ends_only_when_all_pass_with_the_stack_empty() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.player(P1).life, 17, "it resolved");
    assert_eq!((s.turn.step, s.priority), (Step::Upkeep, Some(P0)));
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(
        (s.turn.step, s.priority),
        (Step::Upkeep, Some(P1)),
        "one pass with the stack empty doesn't end the step"
    );
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.step, Step::Draw);
}

/// Rules 502.4 / 503.1a: an ability that triggers during the untap step
/// waits for the upkeep; it and the "at the beginning of your upkeep"
/// triggers are on the stack before the active player first gets priority.
#[test]
fn untap_step_triggers_wait_for_the_upkeep() {
    let s = before_p0s_turn()
        .permanent_tapped(
            P0,
            life_trigger(
                "Untap Watcher",
                Trigger::becomes_untapped(ObjectFilter::attached_self()),
            ),
        )
        .permanent(P0, life_trigger("Upkeep Watcher", Trigger::your_upkeep()))
        .build();
    let (s, log) = priority_log(&s, &[], |s| s.turn.number == 2 && s.priority.is_some());
    assert!(log.iter().all(|(step, _)| *step == Step::End));
    assert_eq!((s.turn.step, s.priority), (Step::Upkeep, Some(P0)));
    assert_eq!(s.stack.len(), 2, "both triggers, before priority");
    let watcher = s.find_on_battlefield_named(P0, "Untap Watcher").unwrap();
    assert!(!s.object(watcher).unwrap().tapped);
}

/// Rules 502.3 / 503.1 / 504.1 / 504.2: permanents untap before the upkeep;
/// the active player draws as the draw step begins, before anyone gets
/// priority in it, and not in the upkeep.
#[test]
fn the_draw_comes_first_in_the_draw_step() {
    let s = before_p0s_turn().battlefield_tapped(P0, &[FOREST]).build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.turn.step, Step::Upkeep);
    assert!(!s.object(forest).unwrap().tapped, "untapped");
    assert_eq!(s.player(P0).hand.len(), 0, "no draw yet");
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.priority, Some(P0));
    assert_eq!(s.player(P0).hand.len(), 1, "drawn before priority");
}

/// Rule 500.5: unspent mana empties as each step and phase ends.
#[test]
fn mana_empties_as_steps_and_phases_end() {
    for (from, to) in [
        (Step::Upkeep, Step::Draw),
        (Step::PrecombatMain, Step::BeginningOfCombat),
        (Step::EndOfCombat, Step::PostcombatMain),
        (Step::End, Step::Cleanup),
    ] {
        let s = Scenario::new()
            .turn(2)
            .step(from)
            .mana(P0, ManaType::Green, 2)
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = act(&s, GameAction::pass(P0));
        assert_eq!(s.turn.step, from);
        assert_eq!(s.player(P0).mana_pool.total(), 2, "kept within {from:?}");
        let s = advance_until(&s, |s| s.turn.step != from);
        assert!(s.turn.step == to || from == Step::End, "{from:?}");
        assert_eq!(s.player(P0).mana_pool.total(), 0, "after {from:?}");
        assert_eq!(s.player(P1).mana_pool.total(), 0, "after {from:?}");
    }
}

/// Rules 500.6 / 507.2 / 511.2 / 513.1: "at the beginning of" a step
/// abilities trigger as it begins and are on the stack when the active
/// player first gets priority in it.
#[test]
fn beginning_of_step_triggers_are_on_the_stack_at_first_priority() {
    for step in [
        Step::Upkeep,
        Step::Draw,
        Step::PrecombatMain,
        Step::BeginningOfCombat,
        Step::EndOfCombat,
        Step::End,
    ] {
        let s = before_p0s_turn()
            .permanent(
                P0,
                life_trigger("Watcher", Trigger::step_begins(step, Who::You)),
            )
            .build();
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == step);
        assert_eq!(s.priority, Some(P0), "{step:?}");
        assert_eq!(s.stack.len(), 1, "{step:?}");
    }
}

/// Rule 513.2: a permanent with "at the beginning of each end step" that
/// enters during the end step doesn't trigger until the next turn's end
/// step; likewise a delayed "at the beginning of the next end step" created
/// during the end step.
#[test]
fn an_end_step_trigger_created_during_the_end_step_waits_for_the_next() {
    let watcher = CardDefinition::creature(
        OracleId::new("test-end-watcher"),
        "End Watcher",
        "{0}",
        &["Beast"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("At the beginning of each end step, you gain 1 life."),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .card_in_hand(P0, watcher)
        .permanent(
            P0,
            free_effect(
                "Later",
                Effect::delayed(DelayedAt::NextEndStep, Effect::gain_life(1)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let later = s.find_on_battlefield_named(P0, "Later").unwrap();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = resolve_top(&activate(&s, P0, later, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.turn.step, Step::End);
    assert!(s.stack.is_empty(), "nothing triggers in this end step");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 2, "both trigger in the next turn's end step");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 514.1: in the cleanup step the active player discards down to
/// their maximum hand size (seven); the other player doesn't.
#[test]
fn the_active_player_discards_to_hand_size_in_cleanup() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .hand(P0, &[FOREST; 9])
        .hand(P1, &[FOREST; 9])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::Cleanup);
    assert_eq!(
        s.pending,
        Some(Decision::Discard {
            player: P0,
            count: 2
        })
    );
    let two = s.player(P0).hand[..2].to_vec();
    let s = choose(&s, P0, two);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 9, "only the active player");
    assert_eq!(s.turn.active_player, P1, "the turn ended");
}

/// Rule 514.2: damage is removed and "until end of turn" effects end
/// simultaneously, so a creature kept alive by a toughness boost survives
/// the cleanup step with the damage gone.
#[test]
fn damage_and_until_end_of_turn_effects_end_together() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .permanent(P0, pumper("Puffer"))
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let puffer = s.find_on_battlefield_named(P0, "Puffer").unwrap();
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&activate(&s, P0, puffer, 0, vec![], Payment::default()).unwrap());
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(puffer)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(puffer).unwrap().damage, 2, "a 3/3 with 2 damage");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    let o = s.object(puffer).expect("it survives the cleanup step");
    assert_eq!(o.damage, 0);
    assert_eq!(s.characteristics(puffer).unwrap().toughness, Some(1));
}

/// Rule 514.3a: when something triggers in the cleanup step (here on the
/// discard to hand size), the trigger goes on the stack and the active
/// player gets priority; once all pass with the stack empty another
/// cleanup step begins, ending "until end of turn" effects created in the
/// first.
#[test]
fn a_trigger_in_cleanup_gives_priority_and_another_cleanup_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .permanent(
            P0,
            life_trigger("Discard Watcher", Trigger::discards(Who::You)),
        )
        .permanent(P0, pumper("Puffer"))
        .hand(P0, &[FOREST; 8])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let puffer = s.find_on_battlefield_named(P0, "Puffer").unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    let one = s.player(P0).hand[..1].to_vec();
    let s = choose(&s, P0, one);
    assert_eq!((s.turn.step, s.priority), (Step::Cleanup, Some(P0)));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!((s.turn.step, s.priority), (Step::Cleanup, Some(P0)));
    let s = resolve_top(&activate(&s, P0, puffer, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.characteristics(puffer).unwrap().power, Some(2));
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.turn.active_player, P1, "another, quiet, cleanup step");
    assert_eq!(
        s.characteristics(puffer).unwrap().power,
        Some(1),
        "the second cleanup step ended the effect"
    );
}

/// Rule 500.8: phases added after the same phase come most recently created
/// first: an additional combat phase, then an additional combat phase
/// followed by an additional main phase, created in the same main phase:
/// the combat and main phase (created last) come first, then the lone
/// combat phase, then the turn goes on as it would have.
#[test]
fn added_phases_come_most_recently_created_first() {
    let horn = || {
        free_effect(
            "Horn",
            Effect::seq(vec![
                Effect::additional_combat_phase(),
                Effect::additional_combat_and_main_phase(),
            ]),
        )
    };
    let combat = [
        Step::BeginningOfCombat,
        Step::DeclareAttackers,
        Step::EndOfCombat,
    ];
    for main in [Step::PrecombatMain, Step::PostcombatMain] {
        let s = Scenario::new()
            .turn(2)
            .step(main)
            .permanent(P0, horn())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let horn = s.find_on_battlefield_named(P0, "Horn").unwrap();
        let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
        let (_, log) = priority_log(&s, &[], |s| s.turn.step == Step::End);
        let mut steps: Vec<Step> = log.into_iter().map(|(s, _)| s).collect();
        steps.dedup();
        let mut expected = vec![main];
        expected.extend(combat);
        expected.push(Step::PostcombatMain);
        expected.extend(combat);
        if main == Step::PrecombatMain {
            expected.extend(combat);
            expected.push(Step::PostcombatMain);
        }
        assert_eq!(steps, expected, "created in {main:?}");
    }
}

/// Rule 500.8: an additional combat phase created during a combat phase
/// comes directly after it, before an additional main phase created
/// earlier.
#[test]
fn a_combat_phase_added_during_an_added_combat_comes_directly_after_it() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .permanent(
            P0,
            free_effect("Assault", Effect::additional_combat_and_main_phase()),
        )
        .permanent(P0, free_effect("Again", Effect::additional_combat_phase()))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let assault = s.find_on_battlefield_named(P0, "Assault").unwrap();
    let again = s.find_on_battlefield_named(P0, "Again").unwrap();
    let s = resolve_top(&activate(&s, P0, assault, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&activate(&s, P0, again, 0, vec![], Payment::default()).unwrap());
    let (_, log) = priority_log(&s, &[], |s| s.turn.step == Step::End);
    let mut steps: Vec<Step> = log.into_iter().map(|(s, _)| s).collect();
    steps.dedup();
    let combat = [
        Step::BeginningOfCombat,
        Step::DeclareAttackers,
        Step::EndOfCombat,
    ];
    let mut expected = combat.to_vec();
    expected.extend(combat);
    expected.push(Step::PostcombatMain);
    expected.extend(combat);
    expected.push(Step::PostcombatMain);
    assert_eq!(steps, expected);
}

/// Rule 510.4: a creature without first strike as the first-strike damage
/// step began deals damage in the regular step even if it gained first
/// strike since; one that had first strike doesn't deal damage again
/// unless it now has double strike.
#[test]
fn who_deals_damage_in_the_second_combat_damage_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Fencer", 2, 2, &[Keyword::FirstStrike]))
        .permanent(P0, gainer("Late Fencer", 3, 3, &[], Keyword::FirstStrike))
        .permanent(
            P0,
            gainer(
                "Doubler",
                1,
                1,
                &[Keyword::FirstStrike],
                Keyword::DoubleStrike,
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fencer = s.find_on_battlefield_named(P0, "Fencer").unwrap();
    let late = s.find_on_battlefield_named(P0, "Late Fencer").unwrap();
    let doubler = s.find_on_battlefield_named(P0, "Doubler").unwrap();
    let s = attack(&s, P0, &[fencer, late, doubler], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::FirstStrikeCombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 17, "Fencer and Doubler");
    let s = resolve_top(&activate(&s, P0, late, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            doubler,
            ability_index(&s, doubler, "Gain it"),
            vec![],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P1).life,
        13,
        "Late Fencer (3) and Doubler again (1), not Fencer"
    );
}

/// Rule 510.4: whether there is a first-strike combat damage step is
/// decided as the combat damage step begins: a creature that gains first
/// strike after blockers are declared makes one.
#[test]
fn first_strike_gained_after_blocks_makes_a_first_strike_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, gainer("Late Fencer", 2, 2, &[], Keyword::FirstStrike))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let late = s.find_on_battlefield_named(P0, "Late Fencer").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[late], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, late);
    let s = resolve_top(&activate(&s, P0, late, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step != Step::DeclareBlockers);
    assert_eq!(s.turn.step, Step::FirstStrikeCombatDamage);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(bears).is_none(), "the bears died first");
    assert!(s.object(late).is_some(), "and dealt no damage back");
}

/// Rules 506.1 / 508.8: a creature that was declared as an attacker keeps the
/// declare blockers and combat damage steps, even if it has left the
/// battlefield before they begin. The next combat starts afresh.
#[test]
fn an_attacker_that_died_keeps_the_combat_steps() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert!(s.object(bears).is_none(), "the attacker died");
    let steps = |s: &GameState, done: Step| {
        let (s, log) = priority_log(s, &[], |s| s.turn.step == done);
        let mut steps: Vec<Step> = log.into_iter().map(|(s, _)| s).collect();
        steps.dedup();
        (s, steps)
    };
    let (s, seen) = steps(&s, Step::EndOfCombat);
    assert_eq!(
        seen,
        [
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::CombatDamage
        ]
    );
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let (_, seen) = steps(&s, Step::EndOfCombat);
    assert_eq!(seen, [Step::BeginningOfCombat, Step::DeclareAttackers]);
}

/// Rule 508.8: the declare blockers and combat damage steps are skipped
/// only if no creature was declared as an attacker or put onto the
/// battlefield attacking: a token created attacking after an empty
/// declaration still gets them.
#[test]
fn a_creature_put_onto_the_battlefield_attacking_keeps_the_combat_steps() {
    let horn = free_effect(
        "Charge Horn",
        Effect::seq(vec![
            Effect::create_tokens(
                CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1),
                1,
            )
            .tapped()
            .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .permanent(P0, horn)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let horn = s.find_on_battlefield_named(P0, "Charge Horn").unwrap();
    let s = attack(&s, P0, &[], P1);
    let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
    let (_, log) = priority_log(&s, &[], |s| s.turn.step == Step::EndOfCombat);
    let mut steps: Vec<Step> = log.into_iter().map(|(s, _)| s).collect();
    steps.dedup();
    assert_eq!(
        steps,
        [
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::CombatDamage
        ]
    );
}

/// Rule 514.3a: an ability that triggers "at the beginning of the next
/// cleanup step" triggers in the cleanup step; players get priority there,
/// and another cleanup step follows before the turn ends.
#[test]
fn at_the_beginning_of_the_next_cleanup_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .permanent(
            P0,
            free_effect(
                "Tidy",
                Effect::delayed(DelayedAt::NextCleanup, Effect::gain_life(1)),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tidy = s.find_on_battlefield_named(P0, "Tidy").unwrap();
    let s = resolve_top(&activate(&s, P0, tidy, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup);
    assert_eq!((s.priority, s.stack.len()), (Some(P0), 1));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(
        s.turn.active_player, P1,
        "a quiet cleanup step ended the turn"
    );
    assert_eq!(s.player(P0).life, 21, "it triggered once");
}

/// Rules 500.8 / 508.1c: an additional combat phase keeps its attack
/// restriction wherever it falls among the added phases: created before an
/// additional combat and main phase, it comes after them, and only then
/// are attackers restricted.
#[test]
fn an_added_combats_restriction_follows_it_among_the_added_phases() {
    let horn = free_effect(
        "Horn",
        Effect::seq(vec![
            Effect::AdditionalCombatPhase {
                only: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            },
            Effect::additional_combat_and_main_phase(),
        ]),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::PostcombatMain)
        .permanent(P0, horn)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let horn = s.find_on_battlefield_named(P0, "Horn").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
    let to_attacks = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    // The combat created last: any creature may attack.
    let s = to_attacks(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    // Then the restricted one.
    let s = to_attacks(&s);
    let only_bear = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: bear,
            target: AttackTarget::Player(P1),
        }],
    )
    .build();
    assert!(apply(&s, only_bear, &ApplyFlags::NONE).is_err());
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 14);
}

/// Rules 502.1 / 502.3: phasing happens first in the untap step, then
/// permanents untap: a tapped permanent that phases in untaps in the same
/// step.
#[test]
fn a_permanent_phasing_in_untaps_in_the_same_untap_step() {
    let phase = CardDefinition::instant(OracleId::new("test-phase-out"), "Test Phase Out", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::phase_out(Objects::Target(0)),
        );
    let s = before_p0s_turn()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, phase)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let spell = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().zone, Zone::PhasedOut);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    let o = s.object(bears).unwrap();
    assert_eq!(o.zone, Zone::Battlefield, "phased in");
    assert!(!o.tapped, "then untapped");
}

/// Rule 511.3: creatures stay in combat through the end of combat step and
/// are removed from combat as it ends.
#[test]
fn creatures_leave_combat_as_the_end_of_combat_step_ends() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(bears).unwrap().is_attacking(), "still attacking");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(!s.object(bears).unwrap().is_attacking());
}

/// Rules 500.8 / 611.2a: "after this phase, there is an additional combat
/// phase. Each of those creatures attacks that combat if able. They can't
/// attack you that combat": it's about the combat phase it adds, neither the
/// one it's created in nor another one added since that comes first; it ends
/// with that phase, or with the turn if the phase never comes.
#[test]
fn an_effect_on_that_combat_applies_in_the_combat_phase_it_adds_alone() {
    let gambit = free_effect(
        "Gambit",
        Effect::seq(vec![
            Effect::additional_combat_phase(),
            Effect::ForAsLongAs {
                condition: ForAsLongAs::DuringAddedCombatPhase,
                effect: Box::new(Effect::restrict(
                    Objects::Matching(ObjectFilter::creature()),
                    Restriction::AttacksEachCombatIfAble,
                )),
            },
        ]),
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::PrecombatMain)
        .permanent(P0, creature("Beast", 2, 2, &[]))
        .permanent(P0, gambit)
        .permanent(P0, free_effect("Again", Effect::additional_combat_phase()))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let beast = s.find_on_battlefield_named(P0, "Beast").unwrap();
    let gambit = s.find_on_battlefield_named(P0, "Gambit").unwrap();
    let again = s.find_on_battlefield_named(P0, "Again").unwrap();
    let use_it = |s: &GameState, id| {
        resolve_top(&activate(s, P0, id, 0, vec![], Payment::default()).unwrap())
    };
    let to_attack = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let to_end_of_combat = |s: &GameState| {
        let none = act(s, GameAction::declare_attackers(P0, vec![]).build());
        advance_until(&none, |s| s.turn.step == Step::EndOfCombat)
    };
    let effects = |s: &GameState| {
        s.continuous_effects
            .iter()
            .filter(|e| {
                matches!(
                    e.duration,
                    mtg_engine::state::Duration::ThroughAddedCombatPhase { .. }
                )
            })
            .count()
    };

    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = use_it(&use_it(&s, gambit), again);
    let words = queries::effects_view(&s, Some(P0))
        .iter()
        .map(|e| format!("{e:?}"))
        .collect::<String>();
    assert!(
        words.contains("during the additional combat phase"),
        "{words}"
    );
    // This combat, and the one added last (which comes first), ask nothing.
    let s = to_attack(&s);
    assert!(!s.must_attack(beast));
    let s = to_attack(&to_end_of_combat(&s));
    assert!(!s.must_attack(beast));
    // "That combat".
    let s = to_attack(&to_end_of_combat(&s));
    assert!(s.must_attack(beast));
    let declare_none = GameAction::declare_attackers(P0, vec![]).build();
    assert!(apply(&s, declare_none, &ApplyFlags::NONE).is_err());
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(effects(&s), 0, "it ended with that combat phase");

    // The turn ends first: nothing carries over to the next turn.
    let end = free_effect("Turn Ender", Effect::EndTheTurn);
    let s = Scenario::new()
        .turn(2)
        .step(Step::BeginningOfCombat)
        .permanent(P0, creature("Beast", 2, 2, &[]))
        .permanent(
            P0,
            free_effect(
                "Gambit",
                Effect::seq(vec![
                    Effect::additional_combat_phase(),
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::DuringAddedCombatPhase,
                        effect: Box::new(Effect::restrict(
                            Objects::Matching(ObjectFilter::creature()),
                            Restriction::AttacksEachCombatIfAble,
                        )),
                    },
                ]),
            ),
        )
        .permanent(P0, end)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let gambit = s.find_on_battlefield_named(P0, "Gambit").unwrap();
    let end = s.find_on_battlefield_named(P0, "Turn Ender").unwrap();
    let s = use_it(&s, gambit);
    assert_eq!(effects(&s), 1);
    let s = use_it(&s, end);
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(effects(&s), 0);
}
