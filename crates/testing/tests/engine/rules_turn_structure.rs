//! Turn structure: extra turns (rule 500.7), skipped turns (614.10), turns
//! taken (500.1) and the maximum hand size in the cleanup step (402.2).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::DelayedAt;
use mtg_engine::*;

/// "This creature gets +2/+0 as long as you've begun an extra turn this
/// game."
fn time_veteran() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Time Veteran"),
        "Time Veteran",
        "{1}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::began_extra_turn_this_game(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}

/// Rule 500.7: "if you've begun an extra turn this game" holds from the
/// extra turn's beginning for the rest of the game (`Window::ThisGame`,
/// turns before last turn included), and only for its player.
#[test]
fn rule_500_7_begun_an_extra_turn_this_game() {
    let s = Scenario::new()
        .turn(3)
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[TIME_WARP])
        .permanent(P0, time_veteran())
        .permanent(P1, time_veteran())
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let mine = s.find_on_battlefield_named(P0, "Time Veteran").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Time Veteran").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_WARP,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(1), "not begun yet");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.power(mine), Some(3), "the extra turn began");
    assert_eq!(s.power(theirs), Some(1));
    let s = advance_until(&s, |s| s.turn.number == 7 && s.priority.is_some());
    assert_eq!(s.power(mine), Some(3), "still, three turns later");
    assert_eq!(s.power(theirs), Some(1));
}

#[test]
fn time_warp_gives_an_extra_turn_after_this_one() {
    let s = Scenario::new()
        .turn(3)
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[TIME_WARP])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_WARP,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.turn.extra_turns.len(), 1);
    assert_eq!(s.turn.extra_turns[0].player, P0);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0, "the extra turn");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P1, "then the normal order resumes");
}

#[test]
fn the_most_recent_extra_turn_is_taken_first() {
    // Rule 500.7: P0 gives P1 an extra turn, then gives itself one: P0's
    // (created last) comes first.
    let s = Scenario::new()
        .turn(3)
        .mana(P0, ManaType::Blue, 10)
        .hand(P0, &[TIME_WARP, TIME_WARP])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let warps: Vec<ObjectId> = s.player(P0).hand.clone();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            warps[0],
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            warps[1],
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P1);
    let s = advance_until(&s, |s| s.turn.number == 6 && s.priority.is_some());
    assert_eq!(
        s.turn.active_player, P1,
        "P1's own turn after its extra one"
    );
}

/// An ability that resolves for free, doing `effect`.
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

/// Rules 500.7 / 614.10: "take an extra turn after this one. Skip the
/// untap step of that turn" (Savor the Moment): the extra turn's untap step
/// is skipped, even when another extra turn, created later, comes first;
/// the later turns untap as usual.
#[test]
fn rule_614_10_an_extra_turn_that_skips_its_untap_step() {
    let s = Scenario::new()
        .turn(3)
        .mana(P0, ManaType::Blue, 8)
        .hand(P0, &[SAVOR_THE_MOMENT, TIME_WARP])
        .battlefield_tapped(P0, &[ISLAND])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVOR_THE_MOMENT,
        vec![],
        Payment::from_pool(),
    ));
    // Time Warp's extra turn, created last, is taken first (500.7).
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_WARP,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
    assert!(!s.object(island).unwrap().tapped, "Time Warp's turn untaps");
    let s = activate_for_mana(&s, P0, island, 0, Payment::default(), ManaType::Blue).unwrap();
    assert!(s.object(island).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0, "Savor the Moment's turn");
    assert!(
        s.object(island).unwrap().tapped,
        "its untap step is skipped"
    );
    let s = advance_until(&s, |s| s.turn.number == 7 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
    assert!(!s.object(island).unwrap().tapped, "a later turn untaps");
}

/// Rules 500.7 / 613.11: "take an extra turn after this one. During that
/// turn, power-up abilities can't be activated": the rule applies during
/// the extra turn only.
#[test]
fn an_extra_turn_with_a_rule_for_that_turn() {
    let s = Scenario::new()
        .turn(3)
        .permanent(
            P0,
            free_effect(
                "Time Lock",
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![
                        StaticAbility::cant_be_activated(ObjectFilter::permanent())
                            .only_power_up_abilities(),
                    ],
                },
            ),
        )
        .battlefield(P0, &[BRAVE_BRAWLER])
        .mana(P0, ManaType::White, 5)
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let lock = s.find_on_battlefield_named(P0, "Time Lock").unwrap();
    let s = resolve_top(&activate(&s, P0, lock, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.turn.extra_turns[0].rules.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.turn.active_player, P0, "the extra turn");
    let brawler = s.find_on_battlefield(P0, &BRAVE_BRAWLER).unwrap();
    let power_up = ability_index(&s, brawler, "Power-up");
    let s = Scenario::new().mana(P0, ManaType::White, 5).add_to(&s);
    assert!(
        activate(&s, P0, brawler, power_up, vec![], Payment::from_pool()).is_err(),
        "power-up abilities can't be activated during that turn"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 6 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.turn.active_player, P0);
    assert!(s.command.is_empty());
    let s = Scenario::new().mana(P0, ManaType::White, 5).add_to(&s);
    assert!(activate(&s, P0, brawler, power_up, vec![], Payment::from_pool()).is_ok());
}

/// Rule 500.1: "doesn't untap during your untap step if it attacked during
/// your last turn" looks at its controller's previous turn, not at the
/// opponent's turn in between.
#[test]
fn attacked_during_your_last_turn() {
    let sled = CardDefinition::creature(OracleId::new("test-sled"), "Test Sled", "{1}", &[], 3, 1)
        .with_ability(Ability::as_long_as(
            Condition::Happened {
                event: EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
                window: Window::YourLastTurn,
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::DoesntUntap,
            },
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, sled)
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let sled = s.find_on_battlefield_named(P0, "Test Sled").unwrap();
    let s = attack(&s, P0, &[sled], P1);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(
        s.object(sled).unwrap().tapped,
        "it attacked during P0's last turn"
    );
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert!(
        !s.object(sled).unwrap().tapped,
        "it didn't attack in turn 3"
    );
}

/// A creature with "At the beginning of combat on your turn, if this
/// creature attacked during your last combat, you gain 1 life."
fn remembers_its_attack() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-again"), "Test Again", "{1}", &[], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Attacked)
                            .object(ObjectFilter::attached_self()),
                        window: Window::YourLastCombat,
                    },
                    Effect::gain_life(1),
                ),
            )
            .with_text("Again."),
        )
}

/// Rules 506.1 / 500.8: "during your last combat" is your latest combat
/// phase that has ended: an earlier one this turn, or else your previous
/// turn's, never the one going on.
#[test]
fn your_last_combat_is_the_one_before_this_one() {
    let s = Scenario::new()
        .permanent(P0, remembers_its_attack())
        .permanent(
            P0,
            free_effect("Horn", Effect::additional_combat_and_main_phase()),
        )
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let creature = s.find_on_battlefield_named(P0, "Test Again").unwrap();
    let horn = s.find_on_battlefield_named(P0, "Horn").unwrap();
    let s = to_declare_attackers(&s);
    assert_eq!(s.player(P0).life, 20, "no combat before this one");
    let s = attack(&s, P0, &[creature], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // The next combat this turn: "your last combat" is the turn's first.
    let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 21);
    // Turn 3: the last combat was turn 1's second, with no attack.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 500.11 / 506.1: a turn whose combat phase was skipped had no
/// combat, so "your last combat" is an earlier turn's.
#[test]
fn your_last_combat_isnt_a_skipped_one() {
    let s = Scenario::new()
        .permanent(P0, remembers_its_attack())
        .permanent(
            P0,
            free_effect(
                "Peace",
                Effect::skip_next_combat_phase(PlayerRef::Controller),
            ),
        )
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let creature = s.find_on_battlefield_named(P0, "Test Again").unwrap();
    let peace = s.find_on_battlefield_named(P0, "Peace").unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[creature], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&activate(&s, P0, peace, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P0).life, 20, "turn 3's combat was skipped");
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P0).life, 21, "it attacked in turn 1's combat");
    // It attacks no more, so turn 5's combat is the last one.
    let s = advance_until(&s, |s| {
        s.turn.number == 7 && s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P0).life, 21);
}

/// The steps with priority or a decision from `s` to the end step.
fn steps_to_end(s: &GameState) -> Vec<Step> {
    let seen = std::cell::RefCell::new(vec![]);
    advance_until(s, |s| {
        let mut seen = seen.borrow_mut();
        if seen.last() != Some(&s.turn.step) {
            seen.push(s.turn.step);
        }
        s.turn.step == Step::End
    });
    seen.into_inner()
}

/// Rules 500.8 / 505.1a: "after this main phase, there is an additional
/// combat phase followed by an additional main phase": both come right
/// after this main phase, then the turn goes on as it would have.
#[test]
fn an_additional_combat_and_main_phase_after_this_main_phase() {
    let assault = || {
        free_effect(
            "Assault Horn",
            Effect::seq(vec![
                Effect::additional_combat_and_main_phase(),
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
            .step(main)
            .permanent(P0, assault())
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        let horn = s.find_on_battlefield_named(P0, "Assault Horn").unwrap();
        let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
        let mut expected = vec![main];
        for _ in 0..2 {
            expected.extend(combat);
            expected.push(Step::PostcombatMain);
        }
        if main == Step::PrecombatMain {
            expected.extend(combat);
            expected.push(Step::PostcombatMain);
        }
        expected.push(Step::End);
        assert_eq!(steps_to_end(&s), expected, "cast in {main:?}");
    }
}

/// Rule 500.8: "there's an additional combat phase after this phase"
/// during a main phase: it comes right after that main phase, then the
/// turn goes on as it would have (Moraug, Fury of Akoum's ruling).
#[test]
fn an_additional_combat_phase_after_a_main_phase() {
    let combat = [
        Step::BeginningOfCombat,
        Step::DeclareAttackers,
        Step::EndOfCombat,
    ];
    for main in [Step::PrecombatMain, Step::PostcombatMain] {
        let s = Scenario::new()
            .step(main)
            .permanent(
                P0,
                free_effect("Combat Horn", Effect::additional_combat_phase()),
            )
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        let horn = s.find_on_battlefield_named(P0, "Combat Horn").unwrap();
        let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
        let mut expected = vec![main];
        expected.extend(combat);
        if main == Step::PrecombatMain {
            expected.extend(combat);
            expected.push(Step::PostcombatMain);
        }
        expected.push(Step::End);
        assert_eq!(steps_to_end(&s), expected, "in {main:?}");
    }
}

/// Rules 500.8 / 603.7a: "there's an additional combat phase after this
/// phase. At the beginning of that combat, [effect]": the delayed trigger
/// is about the combat phase its own instruction created: two of them in
/// one main phase each trigger in their own combat, and the regular combat
/// gets none (Moraug, Fury of Akoum's ruling).
#[test]
fn at_the_beginning_of_that_additional_combat() {
    let horn = || {
        free_effect(
            "Untap Horn",
            Effect::seq(vec![
                Effect::additional_combat_phase(),
                Effect::delayed(
                    DelayedAt::BeginningOfAddedCombat(None),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    },
                ),
            ]),
        )
    };
    for (main, uses) in [(Step::PrecombatMain, 1), (Step::PostcombatMain, 2)] {
        let mut s = Scenario::new()
            .step(main)
            .permanent(P0, horn())
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        let horn = s.find_on_battlefield_named(P0, "Untap Horn").unwrap();
        for _ in 0..uses {
            s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
        }
        // Each combat's beginning: at most one trigger.
        let seen = std::cell::RefCell::new(vec![]);
        let s = advance_until(&s, |s| {
            if s.turn.step == Step::BeginningOfCombat {
                seen.borrow_mut().push(s.stack.len());
            }
            s.turn.step == Step::End
        });
        assert!(seen.into_inner().iter().all(|n| *n <= 1), "in {main:?}");
        assert_eq!(s.player(P0).life, 20 + uses, "in {main:?}");
    }
}

/// Rule 500.8: "after the second main phase this turn, there's an
/// additional combat phase followed by an additional main phase. At the
/// beginning of that combat, [effect]": from the first main phase, the
/// phases come after the second main phase, two such effects the most
/// recent first, and "that combat" is the one each added; from the second
/// main phase, right after it; from a later main phase, nothing (World at
/// War's rulings).
#[test]
fn rule_500_8_additional_phases_after_the_second_main_phase() {
    let horn = || {
        free_effect(
            "War Horn",
            Effect::seq(vec![
                Effect::AdditionalCombatAndMainPhase {
                    after_main_phase: Some(2),
                },
                Effect::delayed(
                    DelayedAt::BeginningOfAddedCombat(None),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    },
                ),
            ]),
        )
    };
    let combat = [
        Step::BeginningOfCombat,
        Step::DeclareAttackers,
        Step::EndOfCombat,
    ];
    // From the upkeep, so that the first main phase's beginning is recorded.
    let position = |main| {
        let s = Scenario::new()
            .step(Step::Upkeep)
            .permanent(P0, horn())
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        advance_until(&s, |s| s.turn.step == main)
    };
    let use_horn = |s: &GameState| {
        let horn = s.find_on_battlefield_named(P0, "War Horn").unwrap();
        resolve_top(&activate(s, P0, horn, 0, vec![], Payment::default()).unwrap())
    };
    // From the first main phase, twice.
    let s = use_horn(&use_horn(&position(Step::PrecombatMain)));
    let seen = std::cell::RefCell::new(vec![]);
    let steps = {
        let all = std::cell::RefCell::new(vec![]);
        let end = advance_until(&s, |s| {
            let mut all = all.borrow_mut();
            if all.last() != Some(&s.turn.step) {
                all.push(s.turn.step);
                if s.turn.step == Step::BeginningOfCombat {
                    seen.borrow_mut().push(s.stack.len());
                }
            }
            s.turn.step == Step::End
        });
        assert_eq!(end.player(P0).life, 22, "each in its own combat");
        all.into_inner()
    };
    let mut expected = vec![Step::PrecombatMain];
    for _ in 0..3 {
        expected.extend(combat);
        expected.push(Step::PostcombatMain);
    }
    expected.push(Step::End);
    assert_eq!(steps, expected);
    assert_eq!(
        seen.into_inner(),
        vec![0, 1, 1],
        "the regular combat gets none"
    );
    // From the second main phase: right after it.
    let mut s = position(Step::PrecombatMain);
    s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = use_horn(&s);
    let mut expected = vec![Step::PostcombatMain];
    expected.extend(combat);
    expected.push(Step::PostcombatMain);
    expected.push(Step::End);
    assert_eq!(steps_to_end(&s), expected);
    // From the third main phase (the one it added): nothing.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(
        steps_to_end(&use_horn(&s)),
        vec![Step::PostcombatMain, Step::End]
    );
}

/// Rules 500.8 / 508.1c: "after this phase, there is an additional combat
/// phase. Only [creatures] can attack during that combat phase": the
/// restriction applies in that combat only.
#[test]
fn an_additional_combat_phase_where_only_some_creatures_can_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            free_effect(
                "War Horn",
                Effect::AdditionalCombatPhase {
                    only: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                },
            ),
        )
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[PLAINS; 5])
        .build();
    let horn = s.find_on_battlefield_named(P0, "War Horn").unwrap();
    let s = attack(&s, P0, &[], P1);
    let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature with flying can attack"
    );
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.turn.attackers_this_combat.is_none());
}

#[test]
fn fatigue_skips_the_next_draw_step() {
    // Rule 500.11: P1's next draw step is skipped entirely.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[FATIGUE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATIGUE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P1).hand.len(), 0, "no draw");
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("skips the draw step"))
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P1).hand.len(), 1, "only the next one was skipped");
}

#[test]
fn the_ninth_doctor_adds_an_upkeep_step() {
    // Rules 500.9 / 500.10a: untapping during its controller's untap step
    // gives that player an additional upkeep step after this one; upkeep
    // triggers happen again in it.
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[THE_NINTH_DOCTOR])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "the Doctor's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_steps, vec![Step::Upkeep]);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.turn.step, Step::Upkeep, "the additional upkeep step");
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.turn.step, Step::Draw);
}

/// Rule 503.2: a position set up in a step after the upkeep is one whose
/// upkeep step has ended: Reset ("only during an opponent's turn after
/// their upkeep step") can be cast there, not in a position set in the
/// upkeep.
#[test]
fn a_position_after_the_upkeep_has_had_its_upkeep() {
    for (step, castable) in [
        (Step::Upkeep, false),
        (Step::Draw, true),
        (Step::PrecombatMain, true),
        (Step::End, true),
    ] {
        let s = Scenario::new()
            .active_player(P1)
            .step(step)
            .hand(P0, &[RESET])
            .build();
        let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
        assert_eq!(s.priority, Some(P0));
        let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
        assert_eq!(
            try_cast(&s, P0, &RESET, vec![], Payment::from_pool()).is_ok(),
            castable,
            "{step:?}"
        );
    }
}

/// Rule 503.2: The Ninth Doctor gives its controller an additional upkeep
/// step; Reset ("only during an opponent's turn after their upkeep step")
/// can't be cast in the first upkeep but can in the additional one.
#[test]
fn after_upkeep_means_after_the_first_upkeep_step() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield_tapped(P1, &[THE_NINTH_DOCTOR])
        .battlefield_tapped(P0, &[ISLAND, ISLAND, FOREST])
        .hand(P0, &[RESET])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    // First upkeep, P0 has priority: too early.
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    assert!(try_cast(&s, P0, &RESET, vec![], Payment::from_pool()).is_err());
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.turn.step, Step::Upkeep, "the additional upkeep step");
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &RESET, vec![], Payment::from_pool()));
    assert!(
        s.permanents()
            .filter(|o| o.controller == P0)
            .all(|o| !o.tapped)
    );
}

/// Rules 614.10 / 614.10b: Fasting lets its controller skip their draw step;
/// the 2 life comes as the first thing in the main phase that follows.
/// Declining draws normally (and Fasting's draw trigger destroys it).
#[test]
fn fasting_may_skip_the_draw_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[FASTING])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(matches!(
        s.pending,
        Some(Decision::MaySkipStep {
            step: Step::Draw,
            ..
        })
    ));
    let skipped = option(&s, P0, 1);
    assert_eq!(skipped.turn.step, Step::PrecombatMain);
    assert_eq!(skipped.player(P0).life, 22);
    assert_eq!(skipped.player(P0).hand.len(), 0);
    let drew = option(&s, P0, 0);
    assert_eq!(drew.turn.step, Step::Draw);
    assert_eq!(drew.player(P0).hand.len(), 1);
    assert_eq!(drew.stack.len(), 1, "Fasting's draw trigger");
}

/// "This artifact doesn't untap during your untap step. If you would begin
/// your turn while this artifact is tapped, you may skip that turn instead.
/// If you do, untap this artifact."
fn vault() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vault"), "Test Vault", "{2}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(true),
            },
            StaticAbility::MaySkipTurn {
                then: Box::new(Effect::Untap(Objects::This)),
            },
        ))
}

/// Rules 614.10 / 614.10b: "if you would begin your turn while this is
/// tapped, you may skip that turn instead. If you do, untap this": asked
/// as the turn would begin; skipping it, the next turn in order begins and
/// the untap is the first thing in it.
#[test]
fn a_player_may_skip_their_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .permanent_tapped(P0, vault())
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let vault = s.find_on_battlefield_named(P0, "Test Vault").unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::MaySkipTurn { player: P0, .. })
    ));
    let taken = option(&s, P0, 0);
    assert_eq!(taken.turn.active_player, P0);
    let taken = advance_until(&taken, |s| s.turn.step == Step::Upkeep);
    assert!(taken.object(vault).unwrap().tapped, "it doesn't untap");
    let turns = s.player(P1).turns_taken;
    let skipped = option(&s, P0, 1);
    let skipped = advance_until(&skipped, |s| s.turn.step == Step::Upkeep);
    assert_eq!(skipped.turn.active_player, P1, "P0's turn was skipped");
    assert_eq!(skipped.player(P1).turns_taken, turns + 1);
    assert!(
        !skipped.object(vault).unwrap().tapped,
        "untapped as P1's turn began"
    );
}

/// Rules 614.10 / 614.10a: "target opponent skips their next two turns":
/// each skipped turn isn't taken; the active player takes the next ones.
#[test]
fn skipped_turns_are_not_taken() {
    let skip = CardDefinition::sorcery(OracleId::new("skip"), "Skip Two", "{0}").spell(
        vec![TargetSpec::opponent()],
        Effect::SkipTurns {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, skip)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let card = s.find_in_hand_named(P0, "Skip Two").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0, "turns 2 and 3 are P0's");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P1);
}

fn restricted_creature(name: &str, restriction: Restriction) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction,
    }))
}

fn untapper() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-untapper"), "Test Untapper", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Untap(Objects::Target(0)),
    )
}

/// Rules 701.26b / 101.2: "can't become untapped": not in its controller's
/// untap step, not by an effect, and a {Q} cost can't be paid; a stun
/// counter on it stays (it doesn't "become untapped", 122.1d).
#[test]
fn a_permanent_that_cant_become_untapped() {
    let frozen = restricted_creature("Frozen", Restriction::CantBecomeUntapped).with_ability(
        Ability::activated(vec![Cost::Untap], vec![], Effect::gain_life(1))
            .with_text("{Q}: gain 1."),
    );
    let s = Scenario::new()
        .permanent_tapped(P0, frozen)
        .card_in_hand(P0, untapper())
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let id = s.find_on_battlefield_named(P0, "Frozen").unwrap();
    assert!(matches!(
        activate(&s, P0, id, 1, vec![], Payment::default()),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let card = s.find_in_hand_named(P0, "Test Untapper").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(id)], Payment::from_pool()).unwrap(),
    );
    assert!(s.object(id).unwrap().tapped, "an effect can't untap it");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    assert!(
        s.object(id).unwrap().tapped,
        "nor its controller's untap step"
    );
}

/// Rules 701.26b / 611.2: a resolved effect's "that creature can't become
/// untapped" (here lasting indefinitely).
#[test]
fn an_effect_can_stop_a_creature_from_becoming_untapped() {
    let freeze = CardDefinition::instant(OracleId::new("test-freeze"), "Test Freeze", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::for_the_rest_of_the_game(Effect::restrict(
                Objects::Target(0),
                Restriction::CantBecomeUntapped,
            )),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, freeze)
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Freeze").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.object(bear).unwrap().tapped);
}

/// Rule 502.3, as extended by "untap this artifact during each other
/// player's untap step".
#[test]
fn a_permanent_that_untaps_during_each_other_players_untap_step() {
    let waterskin = CardDefinition::artifact(OracleId::new("test-waterskin"), "Waterskin", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: ObjectFilter::attached_self(),
            },
        ));
    let s = Scenario::new()
        .permanent_tapped(P0, waterskin)
        .battlefield_tapped(P0, &[FOREST])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let skin = s.find_on_battlefield_named(P0, "Waterskin").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(
        !s.object(skin).unwrap().tapped,
        "untapped in P1's untap step"
    );
    assert!(
        s.object(forest).unwrap().tapped,
        "the rest of P0's permanents don't"
    );
}

/// Rule 500.1: turns taken are counted per player, starting with the
/// current one; "you can't cast this during your first, second, or third
/// turns of the game" (Spider-Man 2099) reads that count.
#[test]
fn turns_taken_count_each_players_turns() {
    let hero = CardDefinition::creature(OracleId::new("test-hero"), "Test Hero", "{0}", &[], 1, 1)
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::AmountAtLeast {
                amount: Amount::TurnsTaken(PlayerRef::Controller),
                n: 4,
            },
        ])));
    let early = Scenario::new()
        .turns_taken(P0, 3)
        .card_in_hand(P0, hero.clone())
        .build();
    let card = early.find_in_hand_named(P0, "Test Hero").unwrap();
    assert!(cast_from(&early, P0, card, vec![], Payment::from_pool()).is_err());
    let later = Scenario::new()
        .turns_taken(P0, 4)
        .card_in_hand(P0, hero)
        .build();
    let card = later.find_in_hand_named(P0, "Test Hero").unwrap();
    assert!(cast_from(&later, P0, card, vec![], Payment::from_pool()).is_ok());
    // The next turn is the other player's.
    let s = Scenario::new()
        .step(Step::End)
        .turns_taken(P0, 1)
        .library(P1, &[FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.player(P0).turns_taken, 1);
    assert_eq!(s.player(P1).turns_taken, 1);
}

/// Rule 500.1: a position that starts on a later turn has had the turns
/// before it, the players taking them in turn: unless it says otherwise,
/// on turn 7 with player 0 active, player 0 is taking their fourth turn and
/// player 1 has taken three; on turn 6, player 0 their third. "You can't
/// cast this during your first, second, or third turns" reads that count,
/// from a `Scenario` and from a `ScenarioSpec` alike.
#[test]
fn rule_500_1_a_position_on_a_later_turn_counts_the_turns_before_it() {
    let hero = || {
        CardDefinition::creature(OracleId::new("test-hero"), "Test Hero", "{0}", &[], 1, 1)
            .with_ability(Ability::CastOnly(Condition::Any(vec![
                Condition::Not(Box::new(Condition::YourTurn)),
                Condition::AmountAtLeast {
                    amount: Amount::TurnsTaken(PlayerRef::Controller),
                    n: 4,
                },
            ])))
    };
    let at = |turn: u32, active: PlayerId| {
        Scenario::new()
            .turn(turn)
            .active_player(active)
            .card_in_hand(active, hero())
            .build()
    };
    let s = at(7, P0);
    assert_eq!(s.player(P0).turns_taken, 4);
    assert_eq!(s.player(P1).turns_taken, 3);
    let card = s.find_in_hand_named(P0, "Test Hero").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
    let s = at(6, P1);
    assert_eq!(s.player(P0).turns_taken, 3);
    assert_eq!(s.player(P1).turns_taken, 3);
    let card = s.find_in_hand_named(P1, "Test Hero").unwrap();
    assert!(cast_from(&s, P1, card, vec![], Payment::from_pool()).is_err());
    // Turn 1: the active player's first turn.
    let s = Scenario::new().build();
    assert_eq!(s.player(P0).turns_taken, 1);
    assert_eq!(s.player(P1).turns_taken, 0);
    // Given counts win.
    let s = Scenario::new().turn(7).turns_taken(P0, 2).build();
    assert_eq!(s.player(P0).turns_taken, 2);
    assert_eq!(s.player(P1).turns_taken, 3);
    // A spec with a turn number counts them the same way.
    let spec: mtg_engine::scenario::ScenarioSpec =
        serde_json::from_value(serde_json::json!({ "turn": 8, "active_player": 1 })).unwrap();
    let s = spec.to_scenario().unwrap().build();
    assert_eq!(s.player(P0).turns_taken, 4);
    assert_eq!(s.player(P1).turns_taken, 4);
}

/// Rule 402.2: "your maximum hand size is ten": the cleanup step discards
/// down to ten instead of seven.
#[test]
fn a_maximum_hand_size_set_by_an_effect() {
    let rings = CardDefinition::artifact(OracleId::new("test-rings"), "Test Rings", "{8}")
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(
            Amount::Fixed(10),
        )));
    let s = Scenario::new()
        .step(Step::End)
        .permanent(P0, rings)
        .hand(P0, &[FOREST; 11])
        .build();
    assert_eq!(s.max_hand_size(P0), Some(10));
    assert_eq!(s.max_hand_size(P1), Some(7));
    let s = advance_until(&s, |s| s.pending.is_some() || s.turn.number == 2);
    assert_eq!(
        s.pending,
        Some(Decision::Discard {
            player: P0,
            count: 1
        })
    );
}

/// Rule 504.1: "you draw a card during each opponent's draw step" (Teferi,
/// Who Slows the Sunset's emblem): drawn with the opponent's draw for the
/// turn, not a triggered ability.
#[test]
fn drawing_during_each_opponents_draw_step() {
    let seer = CardDefinition::artifact(OracleId::new("test-seer"), "Test Seer", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::DrawsDuringOpponentsDrawSteps,
        ));
    let s = Scenario::new()
        .permanent(P0, seer)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let (mine, theirs) = (s.player(P0).hand.len(), s.player(P1).hand.len());
    let s = advance_until(&s, |n| n.turn.number == 2 && n.turn.step == Step::Draw);
    assert!(s.stack.is_empty(), "no trigger");
    assert_eq!(s.player(P1).hand.len(), theirs + 1);
    assert_eq!(s.player(P0).hand.len(), mine + 1);
    // Not in its controller's own draw step.
    let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), mine + 2);
}

/// Rule 402.2: "your maximum hand size is reduced by three for the rest of
/// the game": reductions add up.
#[test]
fn a_maximum_hand_size_reduced_for_the_rest_of_the_game() {
    let idea = |name: &str| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(
            vec![],
            Effect::for_the_rest_of_the_game(Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::MaximumHandSizeChange(Amount::Fixed(-3)),
            )),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, idea("Test Idea A"))
        .card_in_hand(P0, idea("Test Idea B"))
        .build();
    let card = s.find_in_hand_named(P0, "Test Idea A").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.max_hand_size(P0), Some(4));
    let card = s.find_in_hand_named(P0, "Test Idea B").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.max_hand_size(P0), Some(1));
    assert_eq!(s.max_hand_size(P1), Some(7));
}

/// Rules 402.2 / 613.10: "each opponent's maximum hand size is equal to
/// seven minus the number of [cards in your graveyard]": computed for the
/// ability's controller whenever it's asked, never below 0.
#[test]
fn a_maximum_hand_size_may_be_an_amount() {
    let crush = CardDefinition::artifact(OracleId::new("test-crush"), "Test Crush", "{4}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::MaximumHandSize(Amount::Minus(
                Box::new(Amount::Fixed(7)),
                Box::new(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    what: Aggregate::Count,
                }),
            ))),
        }));
    let s = Scenario::new()
        .permanent(P0, crush.clone())
        .graveyard(P0, &[FOREST, FOREST, ISLAND])
        .graveyard(P1, &[FOREST])
        .build();
    assert_eq!(s.max_hand_size(P1), Some(4), "seven minus P0's three cards");
    assert_eq!(s.max_hand_size(P0), Some(7));
    let s = Scenario::new()
        .permanent(P0, crush)
        .graveyard(P0, &[FOREST; 9])
        .build();
    assert_eq!(s.max_hand_size(P1), Some(0));
}

/// Rules 500.11 / 614.10a: "skips their next combat phase": every step of
/// the next combat phase is passed over, once.
#[test]
fn a_player_skips_their_next_combat_phase() {
    let pacifism = CardDefinition::sorcery(OracleId::new("test-truce"), "Test Truce", "{0}").spell(
        vec![],
        Effect::skip_next_combat_phase(PlayerRef::Controller),
    );
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .card_in_hand(P0, pacifism)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let truce = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, truce, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
            || s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.turn.step, Step::PostcombatMain, "no combat this turn");
    assert_eq!(s.player(P0).combat_phases_to_skip, 0);
    // The next one isn't skipped.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.step, Step::DeclareAttackers);
}

/// Rules 500.11 / 611.2a: "target player skips their next combat phase this
/// turn" does nothing once the turn is over (cast on the nonactive player,
/// or after combat), and only one of two combat phases is skipped.
#[test]
fn a_player_skips_their_next_combat_phase_this_turn() {
    let truce = |name: &str, effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![TargetSpec::player()], effect)
    };
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .card_in_hand(
            P0,
            truce(
                "Silence",
                Effect::skip_next_combat_phase_this_turn(PlayerRef::Target(0)),
            ),
        )
        .card_in_hand(
            P0,
            truce(
                "Truce",
                Effect::skip_next_combat_phase(PlayerRef::Target(0)),
            ),
        )
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("charge"), "Charge", "{0}")
                .spell(vec![], Effect::additional_combat_phase()),
        )
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let hand = &s.player(P0).hand;
    let (silence, truce, charge) = (hand[0], hand[1], hand[2]);
    let cast_at = |s: &GameState, card, p| {
        resolve_top(&cast_from(s, P0, card, vec![Target::Player(p)], Payment::default()).unwrap())
    };
    let attackers = |s: &GameState| matches!(s.pending, Some(Decision::DeclareAttackers { .. }));

    // On P0, before combat: no combat this turn, the next one is taken.
    let own = cast_at(&s, silence, P0);
    let own = advance_until(&own, |s| {
        attackers(s) || s.turn.step == Step::PostcombatMain
    });
    assert_eq!(own.turn.step, Step::PostcombatMain);
    let own = advance_until(&own, |s| s.turn.number == 3 && attackers(s));
    assert_eq!(own.turn.active_player, P0);

    // On P1, during P0's turn, or on P0 after combat: nothing is skipped.
    let other = advance_until(&cast_at(&s, silence, P1), |s| {
        s.turn.number == 2 && (attackers(s) || s.turn.step == Step::PostcombatMain)
    });
    assert!(attackers(&other));
    let late = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let late = advance_until(&cast_at(&late, silence, P0), |s| {
        s.turn.number == 3 && (attackers(s) || s.turn.step == Step::PostcombatMain)
    });
    assert!(attackers(&late));

    // Rule 614.10a: with an effect that lasts too, that one is satisfied
    // and this turn's expires.
    let both = cast_at(&cast_at(&s, silence, P0), truce, P0);
    let both = advance_until(&both, |s| s.turn.step == Step::PostcombatMain);
    let both = advance_until(&both, |s| {
        s.turn.number == 3 && (attackers(s) || s.turn.step == Step::PostcombatMain)
    });
    assert!(attackers(&both));

    // Of two combat phases, only the next is skipped.
    let two = cast_at(&s, silence, P0);
    let two = resolve_top(&cast_from(&two, P0, charge, vec![], Payment::default()).unwrap());
    let two = advance_until(&two, |s| {
        attackers(s) || s.turn.step == Step::PostcombatMain
    });
    assert!(attackers(&two));
}

/// Rule 514.2: marked damage is removed in the cleanup step, except from a
/// permanent with "damage isn't removed from this creature during cleanup
/// steps".
#[test]
fn damage_can_stay_marked_through_the_cleanup_step() {
    let keeper = CardDefinition::creature(OracleId::new("keeper"), "Keeper", "{0}", &[], 1, 20)
        .with_ability(Ability::Static(
            StaticAbility::DamageNotRemovedDuringCleanup {
                filter: ObjectFilter::attached_self(),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, keeper)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let keeper = s.find_on_battlefield_named(P0, "Keeper").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(keeper)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(keeper)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(keeper).unwrap().damage, 5);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(keeper).unwrap().damage, 5);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// "At the beginning of your upkeep, you gain 1 life."
fn upkeep_gainer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-upkeep-gainer"), "Upkeep Gainer", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, you gain 1 life."),
        )
}

/// Rules 500.10 / 500.11: "you get two additional upkeep steps after this
/// phase": each is a beginning phase of its own whose untap and draw steps
/// are skipped, directly after the current phase; upkeep triggers trigger
/// in each; then the turn goes on as it would have.
#[test]
fn additional_upkeep_steps_after_this_phase() {
    let splitter = || {
        free_effect(
            "Splitter",
            Effect::AdditionalStepsAfterPhase {
                step: Step::Upkeep,
                count: Amount::Fixed(2),
            },
        )
    };
    for (from, then) in [
        (Step::Upkeep, Step::PrecombatMain),
        (Step::PrecombatMain, Step::BeginningOfCombat),
        (Step::BeginningOfCombat, Step::PostcombatMain),
        (Step::PostcombatMain, Step::End),
    ] {
        let s = Scenario::new()
            .turn(3)
            .step(from)
            .permanent(P0, splitter())
            .permanent(P0, upkeep_gainer())
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        let splitter = s.find_on_battlefield_named(P0, "Splitter").unwrap();
        let s = resolve_top(&activate(&s, P0, splitter, 0, vec![], Payment::default()).unwrap());
        // The rest of the current phase happens first.
        let rest = match from {
            Step::Upkeep => vec![Step::Draw],
            Step::BeginningOfCombat => vec![Step::DeclareAttackers, Step::EndOfCombat],
            _ => vec![],
        };
        let mut s = advance_until(&s, |s| s.turn.step != from);
        let drawn = s.player(P0).hand.len();
        for step in rest {
            assert_eq!(s.turn.step, step, "from {from:?}");
            s = advance_until(&s, |s| s.turn.step != step);
        }
        assert_eq!(s.turn.step, Step::Upkeep, "from {from:?}");
        assert_eq!(s.stack.len(), 1, "the upkeep trigger");
        let s = resolve_top(&s);
        let s = advance_until(&s, |s| s.turn.step != Step::Upkeep || !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::Upkeep, "the second added upkeep");
        let s = resolve_top(&s);
        let s = advance_until(&s, |s| s.turn.step != Step::Upkeep);
        assert_eq!(s.turn.step, then, "the turn goes on from {from:?}");
        assert_eq!(s.player(P0).life, 22, "two upkeep triggers");
        assert_eq!(s.player(P0).hand.len(), drawn, "no draw step");
        assert_eq!(s.turn.number, 3);
    }
}

/// Rules 500.8 / 302.6: "there is an additional beginning phase after this
/// phase", on whoever's turn it is: untap, upkeep and draw steps in the same
/// turn, which then goes on. A creature that came under control this turn is
/// still under it only since then.
#[test]
fn an_additional_beginning_phase_after_a_main_phase() {
    let sun = |player: ControllerFilter| {
        CardDefinition::aura_enchanting_player(
            OracleId::new("test-second-sun"),
            "Second Sun",
            "{0}",
            player,
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::PostcombatMain, PlayerRef::EnchantedPlayer),
                vec![],
                Effect::AdditionalBeginningPhase,
            )
            .with_text("There is an additional beginning phase after this phase."),
        )
    };
    for (caster, whose, player) in [
        (P0, ControllerFilter::You, P0),
        (P1, ControllerFilter::Opponent, P0),
    ] {
        let mut s = Scenario::new()
            .turn(3)
            .step(Step::EndOfCombat)
            .permanent(caster, sun(whose))
            .permanent(P0, upkeep_gainer())
            .battlefield_tapped(P0, &[FOREST])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        let sun = s.find_on_battlefield_named(caster, "Second Sun").unwrap();
        s.object_mut(sun).unwrap().attached_to_player = Some(player);
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        s.object_mut(bears).unwrap().summoning_sick = true;
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.stack.len(), 1, "the main phase trigger");
        let s = resolve_top(&s);
        let view = mtg_engine::queries::turn_view(&s);
        assert!(
            view.phases.iter().any(|p| p.added),
            "shown among the phases"
        );
        let s = advance_until(&s, |s| s.turn.step != Step::PostcombatMain);
        assert_eq!(s.turn.step, Step::Upkeep);
        assert!(!s.object(forest).unwrap().tapped, "untapped");
        assert!(s.object(bears).unwrap().summoning_sick);
        let s = advance_until(&resolve_top(&s), |s| s.turn.step != Step::Upkeep);
        assert_eq!(s.player(P0).life, 21);
        assert_eq!(s.turn.step, Step::Draw);
        assert_eq!(s.player(P0).hand.len(), 1);
        let s = advance_until(&s, |s| s.turn.step != Step::Draw);
        assert_eq!(s.turn.step, Step::End);
        assert_eq!((s.turn.number, s.turn.active_player), (3, P0));
    }
}

/// Rule 500.10a: "you get" additional steps only on your own turn.
#[test]
fn additional_steps_after_a_phase_not_on_another_players_turn() {
    let splitter = free_effect(
        "Splitter",
        Effect::AdditionalStepsAfterPhase {
            step: Step::Upkeep,
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .turn(3)
        .active_player(P1)
        .step(Step::PrecombatMain)
        .permanent(P0, splitter)
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let splitter = s.find_on_battlefield_named(P0, "Splitter").unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&activate(&s, P0, splitter, 0, vec![], Payment::default()).unwrap());
    assert!(s.turn.phases_after.is_empty());
    let s = advance_until(&s, |s| s.turn.step != Step::PrecombatMain);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
}

/// A Marchesa-like permanent: "At the beginning of your upkeep, if you
/// haven't been dealt combat damage since your last turn, you gain 1 life."
fn unharmed_since_your_last_turn() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-unharmed"), "Test Unharmed", "{1}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::new(EventKind::RecipientDealtDamage)
                    .by(Who::You)
                    .with(EventPredicate::Combat(true)),
                window: Window::SinceYourLastTurn,
            })),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Unharmed."),
    )
}

/// Rules 500.1 / 603.4: "since your last turn" is every event since its
/// controller's most recent turn ended — the opponent's turn and an extra
/// turn of theirs after it — and this turn so far.
#[test]
fn since_your_last_turn_spans_the_opponents_turns() {
    let bear = CardDefinition::creature(OracleId::new("test-bear"), "Test Bear", "{1}", &[], 2, 2);
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::PrecombatMain)
        .permanent(P0, unharmed_since_your_last_turn())
        .permanent(P1, bear)
        .permanent(
            P1,
            free_effect(
                "Extra",
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            ),
        )
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let extra = s.find_on_battlefield_named(P1, "Extra").unwrap();
    let s = resolve_top(&activate(&s, P1, extra, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.pending == Some(Decision::DeclareAttackers { player: P1 })
    });
    let bear = s.find_on_battlefield_named(P1, "Test Bear").unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P1, "P1's extra turn, with no attack");
    let life = s.player(P0).life;
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(
        s.player(P0).life,
        life,
        "dealt combat damage in turn 2, since P0's last turn"
    );
    let s = advance_until(&s, |s| s.turn.number == 6 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).life, life + 1, "unharmed since turn 4");
}

/// Rules 402.2 / 613.11: effects that set the maximum hand size and effects
/// that remove it apply in timestamp order, so the latest wins (Spellbook's
/// ruling: a later "your maximum hand size is N" overrides an earlier "no
/// maximum hand size", and vice versa).
#[test]
fn maximum_hand_size_effects_apply_in_timestamp_order() {
    let book = CardDefinition::artifact(OracleId::new("test-book"), "Test Book", "{0}")
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize));
    let rack = CardDefinition::artifact(OracleId::new("test-rack"), "Test Rack", "{0}")
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(
            Amount::Fixed(4),
        )));
    let s = Scenario::new()
        .permanent(P0, book.clone())
        .permanent(P0, rack.clone())
        .build();
    assert_eq!(s.max_hand_size(P0), Some(4), "the later maximum wins");
    let s = Scenario::new()
        .permanent(P0, rack)
        .permanent(P0, book)
        .build();
    assert_eq!(s.max_hand_size(P0), None, "the later 'no maximum' wins");
}

/// Rules 402.2 / 613.11: "you have no maximum hand size for the rest of the
/// game" is one of those effects: it wins over a maximum set before it, and
/// one set after it wins.
#[test]
fn no_maximum_hand_size_for_the_rest_of_the_game_applies_in_timestamp_order() {
    let rack = CardDefinition::artifact(OracleId::new("test-rack"), "Test Rack", "{0}")
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(
            Amount::Fixed(4),
        )));
    let counsel = CardDefinition::sorcery(OracleId::new("test-counsel"), "Test Counsel", "{0}")
        .spell(
            vec![],
            Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
        );
    let s = Scenario::new()
        .permanent(P0, rack.clone())
        .card_in_hand(P0, counsel)
        .card_in_hand(P0, rack)
        .build();
    let card = s.find_in_hand_named(P0, "Test Counsel").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.max_hand_size(P0), None, "after the first rack");
    let card = s.find_in_hand_named(P0, "Test Rack").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.max_hand_size(P0), Some(4), "the later rack");
}

/// Rule 502.3: "doesn't untap during its controller's untap step"
/// doesn't stop "untap during each other player's untap step" (Seedborn
/// Muse's ruling: a creature enchanted by Claustrophobia untaps during the
/// other player's untap step).
#[test]
fn doesnt_untap_during_its_controllers_untap_step_only() {
    let skin = CardDefinition::artifact(OracleId::new("test-skin"), "Test Skin", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: ObjectFilter::attached_self(),
            },
        ))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }));
    let s = Scenario::new()
        .permanent_tapped(P0, skin)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let skin = s.find_on_battlefield_named(P0, "Test Skin").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(
        !s.object(skin).unwrap().tapped,
        "untapped in P1's untap step"
    );
}

/// Rules 500.7, 614.10: "If a player would begin an extra turn, that player
/// skips that turn instead": the extra turn never begins (the next turn in
/// order is taken, with the same turn number), whoever controls the
/// effect.
#[test]
fn rule_614_10_extra_turns_skipped_instead() {
    let nexus = CardDefinition::artifact(OracleId::new("test-nexus"), "Test Nexus", "{5}")
        .with_ability(Ability::Static(StaticAbility::SkipExtraTurns));
    let s = Scenario::new()
        .turn(3)
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[TIME_WARP])
        .permanent(P1, nexus)
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_WARP,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.turn.extra_turns.len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P1, "the extra turn was skipped");
    assert!(s.turn.extra_turns.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
}

/// Rules 500.7, 614.10: "if an opponent would begin an extra turn, that
/// player skips that turn instead" leaves its controller's extra turns.
#[test]
fn rule_614_10_only_opponents_extra_turns_skipped() {
    let hold = CardDefinition::artifact(OracleId::new("test-hold"), "Test Hold", "{4}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::SkipExtraTurns),
        }));
    for (holder, next) in [(P0, P0), (P1, P1)] {
        let s = Scenario::new()
            .turn(3)
            .mana(P0, ManaType::Blue, 5)
            .hand(P0, &[TIME_WARP])
            .permanent(holder, hold.clone())
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST, FOREST, FOREST])
            .build();
        let warp = vec![Target::Player(P0)];
        let s = resolve_top(&cast(&s, P0, &TIME_WARP, warp, Payment::from_pool()));
        let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
        assert_eq!(s.turn.active_player, next, "{holder} has the effect");
    }
}

/// Rule 503.1 (`Window::SinceYourLastUpkeep`): "at the beginning of your
/// upkeep, if this attacked since your last upkeep, you gain 1 life;
/// otherwise you lose 1 life": an attack in your previous turn (after that
/// turn's upkeep) counts at the next upkeep; one before that upkeep doesn't
/// count at the one after it.
#[test]
fn rule_503_1_events_since_your_last_upkeep() {
    let attacked = Condition::Happened {
        event: EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
        window: Window::SinceYourLastUpkeep,
    };
    let runner = CardDefinition::creature(
        OracleId::new("test-runner"),
        "Test Runner",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                attacked,
                Effect::gain_life(1),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ),
        )
        .with_text("At the beginning of your upkeep, if this attacked since your last upkeep, you gain 1 life. Otherwise, you lose 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, runner)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let runner = s.find_on_battlefield_named(P0, "Test Runner").unwrap();
    // Turn 1: it attacks.
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[runner], P1);
    // Turn 3's upkeep: it attacked since the last one.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // Turn 5's upkeep: it didn't attack in turn 3.
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 402.2 / 613.11: "each opponent's maximum hand size is reduced by
/// seven" (Jin-Gitaxias, Core Augur) changes whatever size the player has,
/// in timestamp order with the effects that set it: reduced after "is
/// ten" it's three; "is four" set later wins; never below 0.
#[test]
fn rule_402_2_a_maximum_hand_size_reduced_in_timestamp_order() {
    let reducer = |name: &str| {
        CardDefinition::artifact(OracleId::new(name), name, "{0}").with_ability(Ability::Static(
            StaticAbility::ForPlayers {
                players: ControllerFilter::Opponent,
                ability: Box::new(StaticAbility::MaximumHandSizeChange(Amount::Fixed(-7))),
            },
        ))
    };
    let setter = |name: &str, n: i32| {
        CardDefinition::artifact(OracleId::new(name), name, "{0}").with_ability(Ability::Static(
            StaticAbility::MaximumHandSize(Amount::Fixed(n)),
        ))
    };
    let s = Scenario::new().permanent(P0, reducer("Test Augur")).build();
    assert_eq!(s.max_hand_size(P1), Some(0));
    assert_eq!(s.max_hand_size(P0), Some(7));

    let s = Scenario::new()
        .permanent(P1, setter("Test Ten", 10))
        .permanent(P0, reducer("Test Augur"))
        .build();
    assert_eq!(s.max_hand_size(P1), Some(3), "ten, then reduced by seven");

    let s = Scenario::new()
        .permanent(P0, reducer("Test Augur"))
        .permanent(P1, setter("Test Four", 4))
        .build();
    assert_eq!(s.max_hand_size(P1), Some(4), "set after the reduction");
}

/// Rules 500.9 / 500.10a: "that player gets an additional upkeep step after
/// this step" (Paradox Haze) on that player's own turn, from an ability
/// another player controls; "the first upkeep each turn" doesn't trigger
/// again in the added one.
#[test]
fn rule_500_10a_an_additional_step_for_the_player_whose_turn_it_is() {
    let haze = CardDefinition::artifact(OracleId::new("test-haze"), "Test Haze", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::EachOpponent))
                    .nth(1),
            ),
            vec![],
            Effect::additional_step_for(PlayerRef::Triggering, Step::Upkeep),
        )
        .with_text("At the beginning of each opponent's first upkeep each turn, that player gets an additional upkeep step after this step."),
    );
    let s = Scenario::new()
        .turn(3)
        .step(Step::End)
        .permanent(P0, haze)
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!((s.turn.active_player, s.turn.step), (P1, Step::Upkeep));
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_steps, vec![Step::Upkeep]);
    let s = advance_until(&s, |s| s.turn.extra_steps.is_empty() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep, "the added upkeep");
    let s = advance_until(&s, |s| s.turn.step != Step::Upkeep || !s.stack.is_empty());
    assert!(s.stack.is_empty(), "the added upkeep isn't the first");
    assert_eq!(s.turn.step, Step::Draw);
}

/// Rules 302.6 / 614.10: a creature its player has controlled since the
/// turn began can attack, even when that turn's untap step is skipped
/// (Savor the Moment).
#[test]
fn a_creature_can_attack_in_a_turn_whose_untap_step_is_skipped() {
    let s = Scenario::new()
        .turn(3)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[SAVOR_THE_MOMENT, BEAR_CUB])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().summoning_sick);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVOR_THE_MOMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
    assert!(!s.object(bear).unwrap().summoning_sick);
}

/// Rule 725.1: a resolution that ends the turn does so at once, also when it
/// stopped for a choice on the way.
#[test]
fn rule_725_1_ending_the_turn_after_a_choice() {
    let stop = CardDefinition::sorcery(OracleId::new("test-stop"), "Stop", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
            Effect::EndTheTurn,
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, stop)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Stop").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = option(&s, P0, 1);
    assert_eq!((s.player(P0).life, s.turn.number), (21, 2));
}

/// "[That player] skips each combat phase this turn" (rules 500.11, 614.10):
/// every one, an additional one included.
#[test]
fn every_combat_phase_of_a_turn_skipped() {
    let fighting = |s: &GameState| {
        (Step::BeginningOfCombat as u8..=Step::EndOfCombat as u8).contains(&(s.turn.step as u8))
    };
    let peace = CardDefinition::sorcery(OracleId::new("test-peace"), "Peace", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::SkipCombatPhases { who: Who::You },
            ),
            Effect::additional_combat_and_main_phase(),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, peace)
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let spell = s.find_in_hand_named(P0, "Peace").unwrap();
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    let combat = std::cell::Cell::new(false);
    let s = advance_until(&s, |s| {
        combat.set(combat.get() || fighting(s));
        s.turn.number == 2 && s.turn.step == Step::Upkeep
    });
    assert!(!combat.get());
    // The next turn has its own.
    let s = advance_until(&s, |s| fighting(s) || s.turn.number > 2);
    assert_eq!(s.turn.number, 2);
}

/// "If you had no cards in hand at the beginning of this turn" (rule 500.1):
/// each player's hand as the turn began, whatever happened since.
#[test]
fn the_hand_as_the_turn_began() {
    let crown = CardDefinition::artifact(OracleId::new("test-crown"), "Crown", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::HandAsTurnBegan(PlayerRef::Controller),
            },
        ),
    );
    let s = Scenario::new()
        .permanent(P0, crown)
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P0).hand.len(), 3);
    let crown = s.find_on_battlefield_named(P0, "Crown").unwrap();
    let s = resolve_top(&activate(&s, P0, crown, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 509.1h / 603.4: a creature an effect made blocked "was blocked this
/// turn", with no creature blocking it.
#[test]
fn rule_509_1h_a_creature_an_effect_blocked_was_blocked_this_turn() {
    let was_blocked = Condition::Happened {
        event: EventFilter::new(EventKind::Blocks).with(EventPredicate::BlockedCreature(
            ObjectFilter::attached_self(),
        )),
        window: Window::ThisTurn,
    };
    let druid = CardDefinition::creature(
        OracleId::new("test-druid"),
        "Test Druid",
        "{0}",
        &["Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_dies(),
            was_blocked,
            vec![],
            Effect::gain_life(4),
        )
        .with_text("When this creature dies, if it was blocked this turn, you gain 4 life."),
    );
    let on_target = |name: &str, effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let s = Scenario::new()
        .permanent(P0, druid)
        .card_in_hand(
            P0,
            on_target("Obstruct", Effect::BecomeBlocked(Objects::Target(0))),
        )
        .card_in_hand(P0, on_target("Kill", Effect::Destroy(Objects::Target(0))))
        .step(Step::PrecombatMain)
        .build();
    let druid = s.find_on_battlefield_named(P0, "Test Druid").unwrap();
    let [obstruct, kill] = s.player(P0).hand[..] else {
        panic!("two cards")
    };
    let cast = |s: &GameState, card| {
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Object(druid)])
            .build();
        resolve_top(&act(s, action))
    };
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[druid], P1);
    assert!(cast(&s, kill).stack.is_empty(), "it wasn't blocked");
    let s = resolve_top(&cast(&cast(&s, obstruct), kill));
    assert_eq!(s.player(P0).life, 24);
}

/// Rules 503.1 / 509.1g (`EventPredicate::BlockedCreature`): "if it has
/// been blocked since your last upkeep" sees blocks of that creature only.
#[test]
fn rule_509_1g_a_creature_blocked_since_your_last_upkeep() {
    let blocked = Condition::Happened {
        event: EventFilter::new(EventKind::Blocks).with(EventPredicate::BlockedCreature(
            ObjectFilter::attached_self(),
        )),
        window: Window::SinceYourLastUpkeep,
    };
    let runner = CardDefinition::creature(
        OracleId::new("test-runner"),
        "Test Runner",
        "{0}",
        &["Human"],
        1,
        9,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(blocked, Effect::gain_life(1)),
        )
        .with_text(
            "At the beginning of your upkeep, if this was blocked since your last upkeep, you gain 1 life.",
        ),
    );
    let s = Scenario::new()
        .permanent(P0, runner)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let runner = s.find_on_battlefield_named(P0, "Test Runner").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    for (attacker, life) in [(runner, 21), (bear, 20)] {
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
        let s = attack(&s, P0, &[runner, bear], P1);
        let s = block(&to_declare_blockers(&s), P1, lions, attacker);
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        assert_eq!(resolve_top(&s).player(P0).life, life);
    }
}

/// Rules 500.7, 614.10, 109.5: "if an opponent would begin an extra turn,
/// that player skips that turn instead" leaves your own extra turns alone.
#[test]
fn rule_614_10_only_an_opponents_extra_turns_are_skipped() {
    let trouble = CardDefinition::enchantment(OracleId::new("test-trouble"), "Test Trouble", "{4}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::SkipExtraTurns),
        }));
    for (owner, next) in [(P0, P0), (P1, P1)] {
        let s = Scenario::new()
            .turn(3)
            .mana(P0, ManaType::Blue, 5)
            .hand(P0, &[TIME_WARP])
            .permanent(owner, trouble.clone())
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TIME_WARP,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
        assert_eq!(s.turn.active_player, next, "P0's extra turn, or P1's turn");
    }
}

/// Rule 500.1: "if a player attacked you during their last turn" looks at
/// that player's own previous turn: not at yours, whatever turns were in
/// between, and only at the latest of theirs.
#[test]
fn a_player_attacked_you_during_their_last_turn() {
    let payback = CardDefinition::instant(OracleId::new("test-payback"), "Test Payback", "{2}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::Happened {
                    event: EventFilter::attacked(Who::Any)
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                    window: Window::ThatPlayersLastTurn,
                }),
            }),
        })
        .spell(vec![], Effect::gain_life(1));
    let castable = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Payback").unwrap();
        cast_from(s, P0, card, vec![], Payment::default()).is_ok()
    };
    let main_of = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        })
    };
    let position = |attacker: PlayerId| {
        Scenario::new()
            .turn(2)
            .active_player(attacker)
            .step(Step::DeclareAttackers)
            .battlefield(attacker, &[BEAR_CUB])
            .permanent(
                P0,
                free_effect(
                    "My Hourglass",
                    Effect::ExtraTurn {
                        player: PlayerRef::Controller,
                        rules: vec![],
                    },
                ),
            )
            .permanent(
                P0,
                free_effect(
                    "Their Hourglass",
                    Effect::ExtraTurn {
                        player: PlayerRef::EachOpponent,
                        rules: vec![],
                    },
                ),
            )
            .card_in_hand(P0, payback.clone())
            .library(P0, &[PLAINS; 6])
            .library(P1, &[PLAINS; 6])
            .build()
    };
    let use_glass = |s: &GameState, name: &str| {
        let glass = s.find_on_battlefield_named(P0, name).unwrap();
        resolve_top(&activate(s, P0, glass, 0, vec![], Payment::default()).unwrap())
    };

    let s = position(P1);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let during = advance_until(&s, |s| s.priority == Some(P0));
    assert!(!castable(&during), "that turn is the current one");
    let s = main_of(&s, 3);
    assert_eq!(s.turn.active_player, P0);
    assert!(castable(&s), "attacked during turn 2");

    // An extra turn of yours in between changes nothing.
    let mine = main_of(&use_glass(&s, "My Hourglass"), 4);
    assert_eq!(mine.turn.active_player, P0);
    assert!(castable(&mine), "their last turn is still turn 2");

    // An extra turn of theirs, without an attack, is their last turn.
    let theirs = use_glass(&s, "Their Hourglass");
    let during = main_of(&theirs, 4);
    assert_eq!(during.turn.active_player, P1);
    assert!(castable(&during), "turn 4 hasn't ended");
    let after = main_of(&during, 5);
    assert_eq!(after.turn.active_player, P1, "their own turn");
    assert!(!castable(&after), "no attack during turn 4");

    // Your own attack, during your last turn, doesn't count.
    let s = position(P0);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(!castable(&main_of(&s, 3)));
    let s = main_of(&s, 4);
    assert_eq!(s.turn.active_player, P0);
    assert!(!castable(&s));
}

/// A free instant with this effect.
fn free_instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(
        OracleId::new(format!("test-{}", name.to_lowercase())),
        name,
        "{0}",
    )
    .spell(targets, effect)
}

/// An enchantment: "whenever a creature is dealt damage, you gain 10 life",
/// "whenever a creature dies, you gain 1 life" and "at end of combat, you
/// gain 100 life".
fn watcher() -> CardDefinition {
    let gain = |trigger, n| Ability::triggered(trigger, vec![], Effect::gain_life(n));
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(gain(Trigger::dealt_damage(ObjectFilter::creature()), 10))
        .with_ability(gain(Trigger::dies(ObjectFilter::creature()), 1))
        .with_ability(gain(Trigger::step_begins(Step::EndOfCombat, Who::Any), 100))
}

/// "Deals 2 damage to target creature", then `end`, cast by P0 in the
/// declare blockers step with P1's spell and P0's "+3/+3 until end of
/// combat" for the attacker under it.
fn ended_during_blocks(end: Effect) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, watcher())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            free_instant(
                "Rally",
                vec![],
                Effect::UntilEndOfCombat(Box::new(Effect::pump(
                    Objects::Matching(ObjectFilter::creature().you_control()),
                    3,
                    3,
                ))),
            ),
        )
        .card_in_hand(
            P0,
            free_instant(
                "Peace",
                vec![TargetSpec::creature()],
                Effect::seq(vec![Effect::damage(2, 0), end]),
            ),
        )
        .card_in_hand(P0, free_instant("Boon", vec![], Effect::gain_life(1000)))
        .unknown_library(P1, 3)
        .build();
    let ours = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[ours], P1);
    let s = block(&to_declare_blockers(&s), P1, theirs, ours);
    let cast = |s: &GameState, name: &str, targets: Vec<Target>| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, targets, Payment::default()).unwrap()
    };
    let s = resolve_top(&cast(&s, "Rally", vec![]));
    assert_eq!((s.power(ours), s.toughness(ours)), (Some(5), Some(5)));
    let s = cast(&s, "Boon", vec![]);
    let s = resolve_top(&cast(&s, "Peace", vec![Target::Object(theirs)]));
    (s, ours, theirs)
}

/// Rule 725.2: ending the combat phase. What triggered before doesn't
/// happen (725.2a), the stack is exiled (b), state-based actions are
/// checked (c), everything leaves combat, "until end of combat" ends and
/// the postcombat main phase comes, with no end of combat step (d, e), and
/// what triggered meanwhile goes on the stack there (f).
#[test]
fn rule_725_2_ending_the_combat_phase() {
    let (s, ours, theirs) = ended_during_blocks(Effect::EndTheCombatPhase);
    assert_eq!((s.turn.number, s.turn.step), (1, Step::PostcombatMain));
    assert!(s.object(theirs).is_none(), "its lethal damage was checked");
    assert_eq!(s.exile.len(), 2, "Peace and Boon");
    let bear = s.object(ours).unwrap();
    assert!(!bear.in_combat() && bear.tapped && bear.damage == 0);
    assert_eq!((s.power(ours), s.toughness(ours)), (Some(2), Some(2)));
    assert_eq!(s.stack.len(), 1, "a creature died meanwhile");
    assert_eq!(s.priority, Some(P0));
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 725.1a / 725.1c / 725.1f: ending the turn does the same: a
/// creature its damage destroyed dies, and what that triggers is put on the
/// stack in the cleanup step.
#[test]
fn rule_725_1c_ending_the_turn_checks_state_based_actions() {
    let (s, _, theirs) = ended_during_blocks(Effect::EndTheTurn);
    assert_eq!((s.turn.number, s.turn.step), (1, Step::Cleanup));
    assert!(s.object(theirs).is_none());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rule 725.2g: outside a combat phase it does nothing, and the spell goes
/// on. Rules 725.2d / 500.8: a combat phase added after this one is the
/// next phase.
#[test]
fn rule_725_2g_ending_the_combat_phase_outside_one_or_before_another() {
    let peace = || {
        free_instant(
            "Peace",
            vec![],
            Effect::seq(vec![Effect::EndTheCombatPhase, Effect::gain_life(1)]),
        )
    };
    let cast = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = Scenario::new()
        .card_in_hand(P0, peace())
        .card_in_hand(P0, peace())
        .card_in_hand(
            P0,
            free_instant("Again", vec![], Effect::additional_combat_phase()),
        )
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = cast(&s, "Peace");
    assert_eq!((s.turn.step, s.player(P0).life), (Step::PrecombatMain, 21));
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = cast(&cast(&s, "Again"), "Peace");
    assert_eq!(
        (s.turn.step, s.player(P0).life),
        (Step::BeginningOfCombat, 21)
    );
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 508.2b / 509.2a / 603.2b: "at the beginning of the declare attackers
/// step" and "... declare blockers step" trigger as the step begins, and go
/// on the stack once attackers, or blockers, are declared.
#[test]
fn rule_508_2b_abilities_trigger_as_the_declare_attackers_and_blockers_steps_begin() {
    let gains_as_it_begins = |step| {
        CardDefinition::enchantment(OracleId::new("test-drummer"), "Drummer", "{1}").with_ability(
            Ability::triggered(
                Trigger::step_begins(step, Who::You),
                vec![],
                Effect::gain_life(1),
            ),
        )
    };
    let position = |step| {
        Scenario::new()
            .permanent(P0, gains_as_it_begins(step))
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .build()
    };

    let s = position(Step::DeclareAttackers);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(s.stack.is_empty(), "attackers are declared first");
    // Even with no attackers declared.
    for attackers in [vec![], vec![giant]] {
        let s = attack(&s, P0, &attackers, P1);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!((s.player(P0).life, s.stack.len()), (21, 0));
    }

    let s = position(Step::DeclareBlockers);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[giant], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(s.stack.is_empty(), "blockers are declared first");
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}
