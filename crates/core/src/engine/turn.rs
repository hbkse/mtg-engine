//! Turn structure (rule 500) and turn-based actions (rule 703).
//!
//! Rules implemented here:
//! - 500.1, 501.1, 505.1, 506.1, 512.1: the phases and steps of a turn, in
//!   order, via `Step` (see `crate::turn`); 505.1a: only the first main phase
//!   is precombat.
//! - 500.2 and 505.2: a step with priority ends when all players pass with an
//!   empty stack (`advance_step`); 500.3: untap and quiet cleanup steps end
//!   on their own; 500.12: nothing happens between steps (`enter_step`).
//! - 500.5 / 703.4q: unspent mana empties as each step ends; 500.5b / 514.2:
//!   "until end of turn" effects end in cleanup.
//! - 500.6 / 603.2b: "at the beginning of" triggers trigger as the step
//!   begins and go on the stack before priority (503.1a, 117.3a).
//! - 703.1-703.3: turn-based actions happen first when a step begins, before
//!   state-based actions, triggers and priority, and don't use the stack
//!   (405.6e);
//!   703.2: no player controls them; 703.1a: "at the beginning of" abilities
//!   are triggered abilities instead (`triggers`).
//! - 703.4 (the turn-based actions), of which: 703.4d / 504.1: draw; 703.4i / 508.1: declare attackers; 703.4j / 509.1:
//!   declare blockers; 703.4k-m / 510.1-2: assign and deal combat damage;
//!   703.4n / 514.1: discard to hand size; 703.4p / 514.2: remove damage and
//!   end "this turn" effects.
//! - 502.4, 503.1, 504.2, 505.6, 507.2, 509.2, 510.3, 511.1, 513.1: which
//!   steps give the active player priority.
//! - 513.2: end-step triggers are collected as the step begins, so a
//!   permanent entering during the end step waits for the next turn's.
use crate::ability::StaticAbility;
use crate::action::GameAction;
use crate::engine::ask::{Shown, ask, stopped, yes_or_no};
use crate::engine::asker::Asker;
use crate::engine::priority::give_priority;
use crate::engine::{combat, sba, status, triggers, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{ContinuousEffectKind, Decision, Duration, GameState};
use crate::turn::{ExtraTurnAfterNext, Step};
use crate::zone::Zone;

pub(crate) enum Flow {
    /// Someone has priority or a decision is pending.
    Stop,
    /// Nothing to do in this step; move on to the next one.
    Continue,
}

/// Rules 725.1b-c / 725.2b-c: ending the turn or the combat phase exiles
/// everything on the stack, then state-based actions are checked, with
/// nobody getting priority and no triggered ability put on the stack (those
/// that trigger meanwhile are, the next time someone would get priority:
/// 725.1f, 725.2f).
fn exile_stack_and_check(s: &mut GameState) {
    let entries = std::mem::take(&mut s.stack);
    for entry in entries {
        if let crate::stack::StackSource::Spell(id) = entry.source {
            zones::move_object(s, id, Zone::Exile);
        }
    }
    s.pending = None;
    s.paused_resolution = None;
    s.priority = None;
    while !stopped(s) && !s.is_finished() {
        combat::remove_noncreatures_from_combat(s);
        // Rule 610.3: cards exiled "until" an event come back right after it.
        if !(zones::return_until_exiled(s) | sba::run(s)) {
            break;
        }
    }
}

/// Rule 725.1: "end the turn": everything on the stack is exiled, combat
/// ends, and the cleanup step happens next (725.1a-e).
fn end_the_turn(s: &mut GameState) {
    exile_stack_and_check(s);
    if stopped(s) || s.is_finished() {
        return;
    }
    combat::remove_all_from_combat(s);
    if s.turn.step == Step::Upkeep {
        end_upkeep_effects(s);
    }
    end_combat_phase_effects(s);
    enter_step(s, Step::Cleanup);
}

/// Rule 725.2: "end the combat phase": everything on the stack is exiled,
/// and the combat phase ends without its remaining steps (an end of combat
/// step included, 725.2e, or one added after this step). What a combat
/// phase's end does (511.3, 511.2) and what comes after it are as ever.
fn end_the_combat_phase(s: &mut GameState) {
    exile_stack_and_check(s);
    if stopped(s) || s.is_finished() {
        return;
    }
    s.turn.extra_steps.clear();
    s.turn.lone_step_phase = false;
    s.turn.step = Step::EndOfCombat;
    advance_step(s);
}

/// Ends the turn, or the combat phase, if the spell or ability that just
/// resolved said so (`Effect::EndTheTurn`, `Effect::EndTheCombatPhase`);
/// returns whether it did.
pub(crate) fn end_turn_if_requested(s: &mut GameState) -> bool {
    let turn = std::mem::take(&mut s.turn.end_turn_requested);
    let combat = std::mem::take(&mut s.turn.end_combat_requested);
    if turn {
        end_the_turn(s);
    } else if combat {
        end_the_combat_phase(s);
    }
    turn || combat
}

/// Rule 611.2a: "until the end of your next upkeep" ends with the upkeep step
/// of the active player it saw begin.
fn end_upkeep_effects(s: &mut GameState) {
    let ap = s.turn.active_player;
    zones::end_effects(
        s,
        |d| matches!(d, Duration::ThroughNextUpkeep { player, began: true } if *player == ap),
    );
}

/// Rule 611.2a: "during [player]'s next combat phase", and "that combat" of
/// an additional one, end with the combat phase they applied in, however
/// that ends (511.2, 725.1d).
fn end_combat_phase_effects(s: &mut GameState) {
    let ap = s.turn.active_player;
    zones::end_effects(s, |d| match d {
        Duration::ThroughNextCombatPhase { player, began } => *began && *player == ap,
        Duration::ThroughAddedCombatPhase { began, .. } => *began,
        _ => false,
    });
    // Rules 611.2a / 511.2: "until end of combat on your next turn".
    let turn = s.turn.number;
    s.play_permissions.retain(|p| {
        !(p.until == crate::effect::PlayUntil::EndOfCombatOnYourNextTurn
            && p.granted_by.unwrap_or(p.player) == ap
            && turn > p.granted_on_turn)
    });
}

/// Ends the current step (all players passed with an empty stack) and moves
/// to the next one.
pub(crate) fn advance_step(s: &mut GameState) {
    s.priority = None;
    let next = next_step(s);
    enter_step(s, next);
}

/// Determines the step after the current one, performing the bookkeeping
/// that happens as a step ends.
fn next_step(s: &mut GameState) -> Step {
    if s.turn.step == Step::Upkeep {
        s.turn.upkeep_ended = true;
        // Rule 611.2a: "until the end of your next upkeep".
        end_upkeep_effects(s);
    }
    // Rule 500.9: a step added after this one comes next (the most
    // recently added first).
    if let Some(step) = s.turn.extra_steps.pop() {
        return step;
    }
    // Rules 500.10 / 500.11: a phase added for one step ends with it.
    if std::mem::take(&mut s.turn.lone_step_phase) {
        let step = s.turn.step;
        return next_phase(s, step.after_phase().unwrap_or(Step::Cleanup));
    }
    match s.turn.step {
        // Rule 508.8: no blockers or damage steps if nothing attacked. An
        // attacker that has left combat since still counts.
        Step::DeclareAttackers if !s.turn.had_attackers && !combat::any_attackers(s) => {
            Step::EndOfCombat
        }
        // Rule 510.4: the first-strike damage step exists only if needed.
        Step::DeclareBlockers => {
            if combat::any_first_strikers(s) {
                Step::FirstStrikeCombatDamage
            } else {
                Step::CombatDamage
            }
        }
        // Rule 511.3: everything leaves combat as the end of combat step ends.
        Step::EndOfCombat => {
            combat::remove_all_from_combat(s);
            // Rules 500.5a / 511.2: "until end of combat" effects end as the
            // combat phase ends, mana kept until then among them (702.189a).
            zones::end_effects(s, |d| *d == Duration::UntilEndOfCombat);
            end_combat_phase_effects(s);
            for p in &mut s.players {
                for u in &mut p.mana_pool.units {
                    if u.until_end_of_combat {
                        u.persistent = false;
                        u.until_end_of_combat = false;
                    }
                }
            }
            // Rule 500.8: a phase added after this one comes next (the
            // most recently created first), an additional combat phase with
            // its attack restriction (508.1c); else the postcombat main
            // phase. (`extra_combat_phases` counts combat phases saved
            // before they were kept in `phases_after`.)
            s.turn.combat_phase_id = None;
            if s.turn.extra_combat_phases > 0 {
                added_combat(s)
            } else {
                s.turn.attackers_this_combat = None;
                next_phase(s, Step::PostcombatMain)
            }
        }
        // Rule 500.8: phases added after this main phase come next, the
        // most recently created first.
        step @ (Step::PrecombatMain | Step::PostcombatMain) => {
            if s.turn.extra_combat_phases > 0 {
                added_combat(s)
            } else {
                next_phase(s, step.next().expect("a main phase has a next step"))
            }
        }
        // Rule 500.10: phases added after the beginning phase come next.
        Step::Draw => next_phase(s, Step::PrecombatMain),
        Step::Cleanup if s.turn.repeat_cleanup => {
            s.turn.repeat_cleanup = false;
            Step::Cleanup
        }
        Step::Cleanup => {
            begin_next_turn(s);
            Step::Untap
        }
        step => step.next().expect("cleanup handled above"),
    }
}

/// Rules 500.8 / 508.1c: the most recently created additional combat phase
/// begins, with its attack restriction and its identity.
fn added_combat(s: &mut GameState) -> Step {
    // Phases from saves before they had an identity have none.
    s.turn.combat_phase_id = if s.turn.extra_combat_ids.len() as u32 >= s.turn.extra_combat_phases {
        s.turn.extra_combat_ids.pop()
    } else {
        None
    };
    s.turn.extra_combat_phases -= 1;
    s.turn.attackers_this_combat = s.turn.extra_combat_attackers.pop().flatten();
    Step::BeginningOfCombat
}

/// The step after the current phase: the first step of a phase added after
/// it (rules 500.8, 500.10: the most recently added first), else `then`.
/// Rules 500.10 / 500.11: a phase added for a step that doesn't begin it
/// consists of that step only.
/// Rules 500.8 / 508.1c: an added combat phase (any entry of
/// `phases_after` but the bottom one, where the turn goes on) begins with
/// its identity and attack restriction.
fn next_phase(s: &mut GameState, then: Step) -> Step {
    match s.turn.phases_after.pop() {
        Some(step) => {
            s.turn.lone_step_phase = !step.begins_phase();
            if step == Step::BeginningOfCombat && !s.turn.phases_after.is_empty() {
                s.turn.combat_phase_id = s.turn.extra_combat_ids.pop();
                s.turn.attackers_this_combat = s.turn.extra_combat_attackers.pop().flatten();
            }
            step
        }
        None => then,
    }
}

/// Chooses whose turn is next, each player who may skip theirs asked (rule
/// 614.10), and begins it.
fn begin_next_turn(s: &mut GameState) {
    let ended_player = s.turn.active_player;
    // Rule 500.7: an extra turn comes directly after this one (the most
    // recently created first); otherwise the next player in turn order.
    // Rules 500.7 / 613.11: the rules an extra turn comes with apply
    // during it.
    let mut turn_rules = vec![];
    let next = loop {
        match s.turn.extra_turns.pop() {
            // Rules 614.1b / 614.10: the extra turn is skipped instead.
            Some(t) if skips_extra_turns(s, t.player) && s.player(t.player).in_game() => {
                if s.turn.after_extra_turns.is_none() {
                    s.turn.after_extra_turns = Some(s.next_player_in_game(ended_player));
                }
                s.log(msg!("log-skips-turn", player = s.player_arg(t.player)));
            }
            Some(t) if s.player(t.player).in_game() => {
                // The normal turn order resumes after the extra turns.
                if s.turn.after_extra_turns.is_none() {
                    s.turn.after_extra_turns = Some(s.next_player_in_game(ended_player));
                }
                turn_rules = t.rules;
                s.turn.extra_turn = Some(t.id);
                break t.player;
            }
            Some(_) => continue,
            None => {
                s.turn.extra_turn = None;
                break match s.turn.after_extra_turns.take() {
                    Some(p) if s.player(p).in_game() => p,
                    Some(p) => s.next_player_in_game(p),
                    None => s.next_player_in_game(ended_player),
                };
            }
        }
    };
    let mut next = skip_turns(s, next, &mut turn_rules);
    while let Some(source) = may_skip_turn(s, next) {
        let question = Decision::MaySkipTurn {
            player: next,
            source,
        };
        match ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) {
            Some(true) => {}
            Some(false) => break,
            None => return,
        }
        // Rule 614.10b: what comes with skipping it happens first in the
        // next turn that actually occurs.
        let then = s.object(source).and_then(|src| {
            s.active_statics(src).into_iter().find_map(|st| match st {
                crate::ability::StaticAbility::MaySkipTurn { then } => {
                    Some((*then, src.controller, src.id))
                }
                _ => None,
            })
        });
        s.turn.after_skip.extend(then);
        next = after_skipped_turn(s, next, &mut turn_rules);
        next = skip_turns(s, next, &mut turn_rules);
    }
    start_turn(s, next, turn_rules);
}

/// Rules 614.10 / 614.10a: whose turn comes when `skipped`'s turn is
/// skipped (it's the same turn number: a skipped turn never begins).
fn after_skipped_turn(
    s: &mut GameState,
    skipped: PlayerId,
    turn_rules: &mut Vec<crate::ability::StaticAbility>,
) -> PlayerId {
    s.log(msg!("log-skips-turn", player = s.player_arg(skipped)));
    turn_rules.clear();
    s.turn.extra_turn = None;
    loop {
        match s.turn.extra_turns.pop() {
            // Rules 614.1b / 614.10: an extra turn skipped instead.
            Some(t) if skips_extra_turns(s, t.player) && s.player(t.player).in_game() => {
                s.log(msg!("log-skips-turn", player = s.player_arg(t.player)));
            }
            Some(t) if s.player(t.player).in_game() => {
                *turn_rules = t.rules;
                s.turn.extra_turn = Some(t.id);
                return t.player;
            }
            Some(_) => {}
            None => {
                return match s.turn.after_extra_turns.take() {
                    Some(p) if s.player(p).in_game() => p,
                    _ => s.next_player_in_game(skipped),
                };
            }
        }
    }
}

/// Rules 500.7 / 614.10: "if a player would begin an extra turn, that
/// player skips that turn instead" applies to `player`
/// (`StaticAbility::SkipExtraTurns`, whoever controls it), or "if an
/// opponent would ..." does (the same `ForPlayers`).
fn skips_extra_turns(s: &GameState, player: PlayerId) -> bool {
    use crate::ability::StaticAbility as St;
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| match st {
            St::SkipExtraTurns => true,
            St::ForPlayers { players, ability } => {
                matches!(**ability, St::SkipExtraTurns)
                    && crate::engine::targets::player_is(
                        s,
                        *players,
                        player,
                        crate::engine::asker::Asker::new(src.controller, Some(src.id)),
                    )
            }
            _ => false,
        })
    })
}

/// Rules 614.10 / 614.10a: a player skipping turns doesn't take this one;
/// the next turn in order is taken instead.
fn skip_turns(
    s: &mut GameState,
    mut next: PlayerId,
    turn_rules: &mut Vec<crate::ability::StaticAbility>,
) -> PlayerId {
    let mut guard = 0;
    while s.player(next).turns_to_skip > 0 && guard < 1000 {
        guard += 1;
        s.player_mut(next).turns_to_skip -= 1;
        next = after_skipped_turn(s, next, turn_rules);
    }
    next
}

/// Rule 614.10: a permanent of `player`'s that lets them skip their turn
/// as it would begin ("you may skip that turn instead").
fn may_skip_turn(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|src| src.controller == player)
        .find(|src| {
            s.active_statics(src)
                .iter()
                .any(|st| matches!(st, crate::ability::StaticAbility::MaySkipTurn { .. }))
        })
        .map(|src| src.id)
}

/// Rule 500.1: `next` takes their turn: the bookkeeping as a turn begins.
fn start_turn(s: &mut GameState, next: PlayerId, turn_rules: Vec<crate::ability::StaticAbility>) {
    let ended_player = s.turn.active_player;
    let ended_turn = s.turn.number;
    // Rules 611.2a / 724.1: what applies "during [that player's] next turn"
    // applies to its very end, and ends as the next turn begins.
    zones::end_effects(
        s,
        |d| matches!(d, Duration::DuringNextTurn { player, turn } if *player == ended_player && ended_turn > *turn),
    );
    s.turn.number += 1;
    s.turn.active_player = next;
    // Rule 500.7: the extra turns that come after this one, directly after
    // it, the most recently created first.
    let (after_this, later) = std::mem::take(&mut s.turn.extra_turns_after_next)
        .into_iter()
        .partition(|t| t.after == next);
    s.turn.extra_turns_after_next = later;
    s.turn
        .extra_turns
        .extend(Vec::into_iter(after_this).map(|t: ExtraTurnAfterNext| t.turn));
    s.turn.blockers_pending.clear();
    // What happened this turn becomes what happened last turn.
    crate::engine::history::begin_turn(s, Some(ended_player));
    crate::engine::history::turn_began(s);
    // Rules 611.2a / 500.4: "until your next turn" effects end as that
    // player's turn begins.
    let active = s.turn.active_player;
    // Rule 500.1: the player takes a turn.
    s.player_mut(active).turns_taken += 1;
    zones::end_effects(s, |d| *d == Duration::UntilYourNextTurn(active));
    s.turn.extra_combat_phases = 0;
    crate::engine::history::hands_as_turn_begins(s);
    // Rule 611.2a: "their next combat phase this turn" was that turn's.
    for p in &mut s.players {
        p.combat_phases_to_skip_this_turn = 0;
    }
    s.turn.extra_combat_attackers.clear();
    s.turn.extra_combat_ids.clear();
    s.turn.combat_phase_id = None;
    s.turn.attackers_this_combat = None;
    // Rule 500.7: what the turn comes with applies during it.
    if !turn_rules.is_empty() {
        let abilities = turn_rules
            .into_iter()
            .map(crate::ability::Ability::Static)
            .collect();
        zones::grant_player_abilities(s, next, abilities, vec![]);
    }
    s.turn.declare_attackers_began = false;
    s.turn.upkeep_ended = false;
    s.turn.had_attackers = false;
    s.turn.blockers_declared = false;
    s.turn.extra_steps.clear();
    s.turn.phases_after.clear();
    s.turn.phases_after_main_phase.clear();
    s.turn.lone_step_phase = false;
    // Rules 603.7c / 608.2h: a delayed triggered ability still waiting
    // keeps what it knows of an object it was created about, as it last
    // existed ("at the beginning of the next end step, create a token that's
    // a copy of that artifact", "return it with one fewer counter on it");
    // the rest of the last known information is this turn's.
    let referred_to: std::collections::BTreeSet<ObjectId> = s
        .delayed_triggers
        .iter()
        .flat_map(|d| {
            let about = &d.outer_roles;
            d.targets.iter().chain(&about.object).chain(&about.other)
        })
        .filter_map(|t| match t {
            crate::target::Target::Object(id) => Some(*id),
            _ => None,
        })
        .collect();
    // Rule 607.2: so does one for the rest of the game keep what its source
    // remembered ("a land that a counter was put onto with this artifact").
    let remembering: std::collections::BTreeSet<ObjectId> = s
        .delayed_triggers
        .iter()
        .filter(|d| matches!(d.at, crate::state::DelayedAt::WheneverForRestOfGame(_)))
        .map(|d| d.source)
        .collect();
    let remembered: std::collections::BTreeSet<ObjectId> = remembering
        .into_iter()
        .filter(|id| {
            s.last_known
                .get(id)
                .is_some_and(|was| !was.remembered.is_empty())
        })
        .collect();
    s.last_known
        .retain(|id| referred_to.contains(id) || remembered.contains(id));
    // Rule 113.7a: what's noted this turn on last known
    // information (`source_to_note_on`) end with the turn.
    for lk in s.last_known.unnoted_mut().values_mut() {
        if !lk.ability_resolutions_this_turn.is_empty()
            || !lk.triggers_fired_this_turn.is_empty()
            || !lk.done_once_this_turn.is_empty()
        {
            lk.ability_resolutions_this_turn.clear();
            lk.triggers_fired_this_turn.clear();
            lk.done_once_this_turn.clear();
        }
    }
    // Rule 702.50a: the spell an epic ability copies each upkeep.
    let mut left_stack = std::mem::take(&mut s.left_stack);
    left_stack.retain(|e| s.delayed_trigger_refers_to(e.source_object()));
    s.left_stack = left_stack;
    s.last_known_off_battlefield.clear();
    // Play permissions: "this turn" ones end; "until the end of your next
    // turn" ones end when that player's later turn ends.
    s.play_permissions.retain(|p| match p.until {
        crate::effect::PlayUntil::EndOfTurn => false,
        crate::effect::PlayUntil::WhileExiled
        | crate::effect::PlayUntil::WhileYouControlSource
        | crate::effect::PlayUntil::WhileSourceOnBattlefield
        | crate::effect::PlayUntil::UntilSourceExilesAnother
        | crate::effect::PlayUntil::YourNextEndStep
        | crate::effect::PlayUntil::ThatPlayersNextEndStep
        | crate::effect::PlayUntil::YourNextUpkeep => true,
        crate::effect::PlayUntil::EndOfYourNextTurn => {
            !(ended_player == p.player && ended_turn > p.granted_on_turn)
        }
        // Rule 611.2a: that turn had no combat phase to end it, or it was
        // for that turn alone.
        crate::effect::PlayUntil::EndOfCombatOnYourNextTurn
        | crate::effect::PlayUntil::DuringYourNextTurn => {
            !(ended_player == p.granted_by.unwrap_or(p.player) && ended_turn > p.granted_on_turn)
        }
        // Rules 611.2a / 500.4: "until your next turn" ends as the granting
        // effect's controller's turn begins.
        crate::effect::PlayUntil::YourNextTurn => p.granted_by.unwrap_or(p.player) != active,
    });
    // Rule 603.7b: "until your next turn" delayed abilities end as their
    // controller's turn begins.
    let active = s.turn.active_player;
    s.delayed_triggers.retain(|d| {
        !(d.controller == active
            && matches!(d.at, crate::state::DelayedAt::WheneverUntilYourNextTurn(_)))
    });
    for obj in s.objects.values_mut() {
        obj.abilities_activated_this_turn.clear(); // rule 602.5b
        obj.permission_used_this_turn = false;
        obj.permanent_types_played_this_turn.clear();
        obj.triggers_fired_this_turn.clear();
        obj.done_once_this_turn.clear();
        obj.chosen_modes_this_turn.clear();
        obj.adapts_as_though_no_counters = false; // rule 611.2a: "this turn"
        obj.ability_resolutions_this_turn.clear();
        obj.crewed_by.clear();
        obj.saddled_by.clear();
    }
    // Rules 500.1 / 502.3: the permanents untapped as the turn begins, and
    // who controls them ("the untapped lands they controlled at the
    // beginning of this turn"). Recorded, not announced: it is no change
    // in the game, so nothing triggers on it.
    let untapped: Vec<crate::event::GameEvent> = s
        .battlefield
        .iter()
        .filter_map(|id| s.object(*id))
        .filter(|o| !o.tapped)
        .map(|o| crate::event::GameEvent::UntappedAsTurnBegan {
            object: o.id,
            controller: o.controller,
        })
        .collect();
    for event in untapped {
        crate::engine::history::record(s, event);
    }
    controlled_since_turn_began(s);
}

/// Enters `step`, performing its turn-based actions, and keeps advancing
/// through steps in which nothing happens (untap, and cleanup when quiet).
pub(crate) fn enter_step(s: &mut GameState, step: Step) {
    let mut step = step;
    loop {
        // Rule 614.10: whether the next turn is skipped is to be answered.
        if stopped(s) {
            return;
        }
        s.turn.step = step;
        // Rules 500.5 / 703.4q / 106.4: unspent mana empties as a step
        // ends.
        crate::mechanics::firebending::empty_mana_pools(s);
        // Rules 614.10 / 614.10b: "you may skip that step instead" asks
        // before the step begins.
        if let Some(source) = may_skip(s, step) {
            let question = Decision::MaySkipStep {
                player: s.turn.active_player,
                step,
                source,
            };
            match ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) {
                None => return,
                Some(true) => {
                    skip_step(s, step, source);
                    step = next_step(s);
                    continue;
                }
                Some(false) => {}
            }
        }
        // Rules 500.11 / 614.10a: a skipped combat phase is passed over,
        // every step of it; what follows it comes next (an additional
        // combat phase, else the postcombat main phase).
        let ap = s.turn.active_player;
        let player = s.player(ap);
        if step == Step::BeginningOfCombat
            && (player.combat_phases_to_skip > 0 || player.combat_phases_to_skip_this_turn > 0)
        {
            // Rule 614.10a: one effect is satisfied, any other remains. Of an
            // effect that lasts and one that ends with the turn, the one
            // that lasts goes first (616.1e: the player skipping loses the
            // fewest phases that way).
            let player = s.player_mut(ap);
            if player.combat_phases_to_skip > 0 {
                player.combat_phases_to_skip -= 1;
            } else {
                player.combat_phases_to_skip_this_turn -= 1;
            }
            s.log(msg!("log-skips-combat", player = s.player_arg(ap)));
            s.turn.step = Step::EndOfCombat;
            step = next_step(s);
            continue;
        }
        // Rule 500.11: "skip each combat phase".
        if step == Step::BeginningOfCombat
            && s.static_sources().any(|src| {
                s.active_statics(src).iter().any(|st| {
                    matches!(st, crate::ability::StaticAbility::SkipCombatPhases { who }
                        if GameState::who_ok(*who, ap, src.controller))
                })
            })
        {
            s.log(msg!("log-skips-combat", player = s.player_arg(ap)));
            s.turn.step = Step::EndOfCombat;
            step = next_step(s);
            continue;
        }
        // Rule 500.11: a skipped step is passed over as though it didn't
        // exist.
        if skips(s, step) {
            s.log(msg!(
                "log-skips-step",
                player = s.player_arg(s.turn.active_player),
                step = crate::engine::log::step(step)
            ));
            step = next_step(s);
            continue;
        }
        s.log(msg!(
            "log-turn-step",
            turn = s.turn.number,
            player = s.player_arg(s.turn.active_player),
            step = crate::engine::log::step(step)
        ));
        // Rule 614.10b: the action that came with skipping the previous
        // step is the first thing to happen in this one.
        for (effect, controller, source) in std::mem::take(&mut s.turn.after_skip) {
            let ctx = crate::state::ResolutionContext::new(controller, source);
            crate::engine::resolve::execute(s, &effect, &ctx);
        }
        match begin_step(s) {
            Flow::Stop => return,
            Flow::Continue => step = next_step(s),
        }
    }
}

/// Rule 614.10: a permanent of the active player's that lets them skip
/// `step` ("you may skip that step instead").
fn may_skip(s: &GameState, step: Step) -> Option<crate::ids::ObjectId> {
    let _layers = s.layer_session();
    let ap = s.turn.active_player;
    s.static_sources()
        .filter(|src| src.controller == ap)
        .find(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, crate::ability::StaticAbility::MaySkipStep { step: skippable, .. }
                    if *skippable == step)
            })
        })
        .map(|src| src.id)
}

/// Rules 614.10 / 614.10b: the active player skips `step`, as `source` lets
/// them, and what comes with that waits for the next step.
fn skip_step(s: &mut GameState, step: Step, source: crate::ids::ObjectId) {
    let then = s.object(source).and_then(|src| {
        s.active_statics(src).into_iter().find_map(|st| match st {
            crate::ability::StaticAbility::MaySkipStep {
                step: skippable,
                then,
            } if skippable == step => Some((*then, src.controller, src.id)),
            _ => None,
        })
    });
    s.log(msg!(
        "log-skips-step",
        player = s.player_arg(s.turn.active_player),
        step = crate::engine::log::step(step)
    ));
    s.turn.after_skip.extend(then);
}

/// Rules 614.1b / 614.10: whether the active player skips `step` as it
/// would begin: "skip your [step]" statics, or a "skip your next [step]"
/// effect, which is used up (614.10a: one per effect). Nothing scheduled
/// for a skipped step happens, since it never begins.
fn skips(s: &mut GameState, step: Step) -> bool {
    let ap = s.turn.active_player;
    let by_static = s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, crate::ability::StaticAbility::SkipStep { who, step: skipped }
                if *skipped == step && GameState::who_ok(*who, ap, src.controller))
        })
    });
    if by_static {
        return true;
    }
    let pending = &mut s.player_mut(ap).skip_next;
    if let Some(i) = pending.iter().position(|x| *x == step) {
        pending.remove(i);
        return true;
    }
    false
}

fn begin_step(s: &mut GameState) -> Flow {
    // Rule 603.2c: the step's turn-based actions are a new event.
    crate::engine::history::new_group(s);
    let ap = s.turn.active_player;
    // Rule 603.7a: "at the beginning of [this step] on your next turn":
    // the active player's, created on an earlier turn. They go on the
    // stack the next time a player would receive priority (603.3b), after
    // the step's turn-based actions (508.2b: after attackers are declared).
    let (turn, step) = (s.turn.number, s.turn.step);
    triggers::queue_delayed_where(s, |d| {
        d.at == crate::state::DelayedAt::StepOfYourNextTurn(step)
            && d.controller == ap
            && d.created_turn < turn
    });
    // Rule 603.7a: "at the beginning of [this step] of that player's next
    // turn", likewise.
    triggers::queue_delayed_where(s, |d| {
        d.at == crate::state::DelayedAt::StepOfNextTurnOf(
            step,
            crate::effect::PlayerRef::Specific(ap),
        ) && d.created_turn < turn
    });
    match s.turn.step {
        // Rules 502.3 / 502.4: no priority during untap.
        Step::Untap => untap_step(s),
        Step::Upkeep => {
            // Rule 611.2a: "until your next upkeep" ends as it begins.
            zones::end_effects(s, |d| *d == Duration::UntilNextUpkeep(ap));
            for e in &mut s.continuous_effects {
                if let Duration::ThroughNextUpkeep { player, began } = &mut e.duration
                    && *player == ap
                {
                    *began = true;
                }
            }
            s.play_permissions.retain(|p| {
                !(p.until == crate::effect::PlayUntil::YourNextUpkeep && p.player == ap)
            });
            // Rule 503.1: no turn-based actions; 503.1a: upkeep triggers go on
            // the stack before the active player gets priority.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::Upkeep,
                    player: ap,
                },
            );
            // Rule 603.7: "at the beginning of the next turn's upkeep".
            triggers::queue_delayed(s, crate::state::DelayedAt::NextUpkeep);
            priority(s, ap)
        }
        Step::Draw => {
            // Rule 603.2b: "at the beginning of each player's draw step"
            // abilities trigger as the step begins, before its turn-based
            // action.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::Draw,
                    player: ap,
                },
            );
            // Rules 504.1 / 703.4d: the active player draws (an instruction
            // to draw one card, rule 121.2); 103.8a: the starting player
            // skips the draw of their first turn.
            if s.turn.number > 1 {
                crate::engine::zones::draw_cards(s, ap, 1, &[]);
            } else {
                s.log(msg!("log-first-turn-draw-skipped"));
            }
            // Rule 504.1: "you draw a card during each opponent's draw step".
            let others: Vec<PlayerId> = s
                .players
                .iter()
                .map(|p| p.id)
                .filter(|p| *p != ap && s.player(*p).in_game())
                .collect();
            for p in others {
                let n = s
                    .player_statics(p, |st| {
                        matches!(
                            st,
                            crate::ability::StaticAbility::DrawsDuringOpponentsDrawSteps
                        )
                    })
                    .len();
                for _ in 0..n {
                    crate::engine::zones::draw_cards(s, p, 1, &[]);
                }
            }
            priority(s, ap)
        }
        // Rule 505.6: after the turn-based actions, "at the beginning of your
        // first main phase" abilities trigger (505.1a: only the first main
        // phase is the precombat one), then the active player gets priority.
        Step::PrecombatMain | Step::PostcombatMain => {
            let step = s.turn.step;
            // Rules 505.4 / 703.4f: turn-based actions as the precombat
            // main phase begins (a lore counter on each Saga, 715.3c).
            if step == Step::PrecombatMain {
                crate::mechanics::precombat_main_actions(s);
            }
            triggers::fire(s, crate::event::GameEvent::StepBegan { step, player: ap });
            // Rule 500.8: phases to be added after this main phase.
            if !s.turn.phases_after_main_phase.is_empty() {
                let nth = crate::engine::resolve::main_phase_number(s);
                let (now, later): (Vec<_>, Vec<_>) =
                    std::mem::take(&mut s.turn.phases_after_main_phase)
                        .into_iter()
                        .partition(|(n, _)| *n == nth);
                s.turn.phases_after_main_phase = later;
                for (_, id) in now {
                    crate::engine::resolve::add_combat_and_main_phase(s, id);
                }
            }
            priority(s, ap)
        }
        Step::EndOfCombat => {
            // Rules 511.1 / 511.2: "at end of combat" abilities trigger as
            // the end of combat step begins, then the active player gets
            // priority.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::EndOfCombat,
                    player: ap,
                },
            );
            triggers::queue_delayed(s, crate::state::DelayedAt::EndOfCombat);
            priority(s, ap)
        }
        Step::BeginningOfCombat => {
            s.turn.had_attackers = false;
            s.turn.blockers_declared = false;
            // Rules 611.2a / 500.8: a combat phase of the active player's
            // begins: "during [their] next combat phase" effects apply.
            // An added combat phase's "that combat" effects apply in it.
            let added = s.turn.combat_phase_id;
            for e in &mut s.continuous_effects {
                match &mut e.duration {
                    Duration::ThroughNextCombatPhase { player, began } if *player == ap => {
                        *began = true;
                    }
                    Duration::ThroughAddedCombatPhase { id, began } if added == Some(*id) => {
                        *began = true;
                    }
                    _ => {}
                }
            }
            // Rule 507.2: "at the beginning of combat" triggers, then priority.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::BeginningOfCombat,
                    player: ap,
                },
            );
            // Rules 500.8 / 603.7a: "at the beginning of that combat", in
            // that additional combat phase.
            if let Some(id) = s.turn.combat_phase_id {
                triggers::queue_delayed_where(s, |d| {
                    d.at == crate::state::DelayedAt::BeginningOfAddedCombat(Some(id))
                });
            }
            priority(s, ap)
        }
        Step::DeclareAttackers => {
            s.turn.declare_attackers_began = true;
            // Rules 508.2b / 603.2b: abilities that trigger at the beginning
            // of the step go on the stack once attackers are declared.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::DeclareAttackers,
                    player: ap,
                },
            );
            // Rules 508.1 / 703.4i: the active player declares attackers.
            s.turn.attackers_chosen = None;
            s.pending = Some(attacker_decision(s, ap));
            Flow::Stop
        }
        Step::DeclareBlockers => {
            s.turn.blockers_declared = true;
            // Rules 509.2a / 603.2b: as at the declare attackers step.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::DeclareBlockers,
                    player: ap,
                },
            );
            // Rules 509.1 / 703.4j: each defending player declares blockers.
            s.turn.blockers_pending = combat::defending_players(s);
            next_blocker_decision(s)
        }
        // Rules 510.1-510.3 / 703.4k-m: assign and deal damage, then priority.
        // The step's beginning is recorded first (rule 510.4: whether this
        // combat had a first-strike combat damage step).
        Step::FirstStrikeCombatDamage | Step::CombatDamage => {
            let step = s.turn.step;
            triggers::fire(s, crate::event::GameEvent::StepBegan { step, player: ap });
            combat::begin_combat_damage(s)
        }
        Step::End => {
            // Rules 611.2a / 513.1: "until the next end step" effects end as
            // it begins, before its triggers.
            zones::end_effects(s, |d| *d == Duration::UntilNextEndStep);
            // Rule 611.2a: "until your next end step" play permissions end
            // as the end step of the granting effect's controller begins
            // ("your" is theirs, whoever may play the card), "until that
            // player's" ones as the end step of whoever may play it does.
            s.play_permissions.retain(|p| match p.until {
                crate::effect::PlayUntil::YourNextEndStep => p.granted_by.unwrap_or(p.player) != ap,
                crate::effect::PlayUntil::ThatPlayersNextEndStep => p.player != ap,
                _ => true,
            });
            // Rules 513.1 / 513.2: end-step triggers, then priority.
            triggers::fire(
                s,
                crate::event::GameEvent::StepBegan {
                    step: Step::End,
                    player: ap,
                },
            );
            // Rule 603.7: "at the beginning of the next end step" delayed triggers.
            triggers::queue_delayed(s, crate::state::DelayedAt::NextEndStep);
            // Rule 603.7a: "at the beginning of the end step on your next
            // turn": the active player's, created on an earlier turn.
            let turn = s.turn.number;
            triggers::queue_delayed_where(s, |d| {
                d.at == crate::state::DelayedAt::EndStepOfYourNextTurn
                    && d.controller == ap
                    && d.created_turn < turn
            });
            // Rule 603.7a: "at the beginning of [that player]'s next end
            // step".
            triggers::queue_delayed_where(s, |d| {
                d.at == crate::state::DelayedAt::NextEndStepOf(crate::effect::PlayerRef::Specific(
                    ap,
                ))
            });
            // Rules 500.7 / 603.7a: "at the beginning of that turn's end
            // step", in that extra turn.
            if let Some(id) = s.turn.extra_turn {
                triggers::queue_delayed_where(s, |d| {
                    d.at == crate::state::DelayedAt::EndStepOfExtraTurn(Some(id))
                });
            }
            priority(s, ap)
        }
        Step::Cleanup => cleanup_step(s),
    }
}

fn priority(s: &mut GameState, player: PlayerId) -> Flow {
    give_priority(s, player);
    Flow::Stop
}

/// Rule 611.2a: ends the effects lasting until (`through` false) or through
/// (`through` true) `ap`'s untap step: those naming `ap`, and for those
/// tied to each affected object's controller, the objects `ap` controls
/// stop being affected (the effect ends once none is left).
fn end_untap_step_durations(s: &mut GameState, ap: PlayerId, through: bool) {
    let tied = |d: &Duration| match d {
        Duration::ThroughNextUntapStep(p) if through => Some(*p),
        Duration::UntilNextUntapStep(p) if !through => Some(*p),
        _ => None,
    };
    if !s
        .continuous_effects
        .iter()
        .any(|e| tied(&e.duration).is_some())
    {
        return;
    }
    let apart = |s: &GameState, id: &ObjectId| s.object(*id).is_some_and(|o| o.controller != ap);
    let mut ending = vec![];
    let mut kept: Vec<(usize, Vec<ObjectId>)> = vec![];
    for (i, e) in s.continuous_effects.iter().enumerate() {
        match tied(&e.duration) {
            Some(Some(p)) if p == ap => ending.push(e.clone()),
            Some(None) => {
                let rest: Vec<ObjectId> = e
                    .affected
                    .iter()
                    .copied()
                    .filter(|id| apart(s, id))
                    .collect();
                if rest.is_empty() {
                    ending.push(e.clone());
                } else if rest.len() < e.affected.len() {
                    kept.push((i, rest));
                }
            }
            _ => {}
        }
    }
    for (i, rest) in kept {
        s.continuous_effects[i].affected = rest;
    }
    zones::end_effects_where(s, |e| ending.contains(e));
}

/// Rules 502.3 / 611.2a: `ap`'s untap step ends: an effect lasting through
/// several of their untap steps has one fewer left. One tied to each affected
/// object's controller goes on apart for the objects `ap` controls, which
/// have had a step the others haven't.
fn count_untap_steps(s: &mut GameState, ap: PlayerId) {
    let left = |steps: u32, player: Option<PlayerId>| match steps {
        0..=2 => Duration::ThroughNextUntapStep(player),
        _ => Duration::ThroughNextUntapSteps {
            player,
            steps: steps - 1,
        },
    };
    for i in 0..s.continuous_effects.len() {
        let Duration::ThroughNextUntapSteps { player, steps } = s.continuous_effects[i].duration
        else {
            continue;
        };
        if player == Some(ap) {
            s.continuous_effects[i].duration = left(steps, player);
        } else if player.is_none() {
            let (counted, rest): (Vec<ObjectId>, Vec<ObjectId>) = s.continuous_effects[i]
                .affected
                .iter()
                .partition(|id| s.object(**id).is_some_and(|o| o.controller == ap));
            if counted.is_empty() {
                continue;
            }
            let mut effect = s.continuous_effects[i].clone();
            effect.duration = left(steps, None);
            effect.affected = counted;
            if rest.is_empty() {
                s.continuous_effects[i] = effect;
            } else {
                s.continuous_effects[i].affected = rest;
                zones::rule_holder_apart(s, &mut effect);
                s.continuous_effects.push(effect);
            }
        }
    }
}

/// Rule 302.6: as the active player's turn begins, whether or not it has an
/// untap step (or more than one, 500.8): they control these permanents
/// continuously from here on.
pub(crate) fn controlled_since_turn_began(s: &mut GameState) {
    let ap = s.turn.active_player;
    // Rule 702.26d: phasing out, even just now, doesn't end that control.
    let ids: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.controller == ap && matches!(o.zone, Zone::Battlefield | Zone::PhasedOut))
        .map(|o| o.id)
        .collect();
    for id in ids {
        if let Some(obj) = s.object_mut(id) {
            obj.summoning_sick = false;
        }
    }
}

/// Rule 502: untap step. The active player is asked what untaps when effects
/// give them a choice of it (`Decision::UntapStep`).
fn untap_step(s: &mut GameState) -> Flow {
    // Rule 502.1: phasing, before anything untaps.
    crate::mechanics::untap_step_begins(s);
    let ap = s.turn.active_player;
    // Rule 611.2a: "until [its controller's] next untap step" ends as the
    // step begins.
    end_untap_step_durations(s, ap, false);
    let choice = untap_choice(s, ap);
    let Decision::UntapStep {
        candidates,
        optional,
        limits,
        chosen_types,
        ..
    } = &choice
    else {
        unreachable!()
    };
    let choose = !candidates.is_empty()
        && (!optional.is_empty()
            || !chosen_types.is_empty()
            || limits.iter().any(|l| l.among.len() > l.max as usize));
    let untap = if choose {
        let answer = ask(s, choice.clone(), Shown::Now, |s, answer| match answer {
            GameAction::ChooseObjects { objects, .. } => {
                check_untapped(s, candidates, optional, limits, chosen_types, objects)?;
                Ok(objects.clone())
            }
            _ => Err(InvalidAction::NoDecisionPending),
        });
        match answer {
            Some(untap) => untap,
            None => return Flow::Stop,
        }
    } else {
        candidates.clone()
    };
    finish_untap_step(s, untap);
    Flow::Continue
}

/// Rule 502.3: the permanents the active player may untap: the tapped ones
/// they control that nothing keeps tapped ("doesn't untap during its
/// controller's untap step"), with the choices effects give them.
fn untap_choice(s: &GameState, ap: PlayerId) -> Decision {
    use crate::ability::StaticAbility;
    let _layers = s.layer_session();
    let candidates: Vec<ObjectId> = s
        .permanents_controlled_by(ap)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.tapped) && !s.doesnt_untap(*id))
        .collect();
    let optional: Vec<ObjectId> = candidates
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).is_some_and(|o| {
                s.active_statics(o)
                    .iter()
                    .any(|st| matches!(st, StaticAbility::MayChooseNotToUntap))
            })
        })
        .collect();
    let mut limits = vec![];
    let mut chosen_types = vec![];
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            match st {
                StaticAbility::UntapLimit { who, filter, max }
                    if GameState::who_ok(who, ap, src.controller) =>
                {
                    let among = candidates
                        .iter()
                        .copied()
                        .filter(|id| {
                            crate::engine::targets::object_matches(
                                s,
                                &filter,
                                *id,
                                Asker::new(src.controller, Some(src.id)),
                            )
                        })
                        .collect();
                    limits.push(crate::state::UntapLimit { among, max });
                }
                StaticAbility::UntapOnlyChosenType { who, types }
                    if GameState::who_ok(who, ap, src.controller) =>
                {
                    chosen_types.push(types);
                }
                _ => {}
            }
        }
    }
    Decision::UntapStep {
        player: ap,
        candidates,
        optional,
        limits,
        chosen_types,
    }
}

/// Rule 502.3: checks that `untap`, the answer to `Decision::UntapStep`, is a
/// set of permanents the active player could have determined to untap.
fn check_untapped(
    s: &GameState,
    candidates: &[ObjectId],
    optional: &[ObjectId],
    limits: &[crate::state::UntapLimit],
    chosen_types: &[Vec<crate::card::CardType>],
    untap: &[ObjectId],
) -> Result<(), InvalidAction> {
    let invalid = |reason: crate::i18n::Message| Err(InvalidAction::InvalidChoice { reason });
    for (i, id) in untap.iter().enumerate() {
        if !candidates.contains(id) {
            return invalid(crate::i18n::msg!(
                "errors-cant-untap",
                object = id.to_string()
            ));
        }
        if untap[..i].contains(id) {
            return invalid(crate::i18n::msg!(
                "errors-chosen-twice",
                object = id.to_string()
            ));
        }
    }
    let count = |among: &[ObjectId]| untap.iter().filter(|id| among.contains(id)).count();
    if limits.iter().any(|l| count(&l.among) > l.max as usize) {
        return invalid(crate::i18n::msg!("errors-untap-limit"));
    }
    // One type chosen for each "chooses a type" effect: some choice must
    // allow exactly these.
    let mut choices: Vec<Vec<crate::card::CardType>> = vec![vec![]];
    for types in chosen_types {
        choices = choices
            .into_iter()
            .flat_map(|chosen| {
                types.iter().map(move |t| {
                    let mut c = chosen.clone();
                    c.push(*t);
                    c
                })
            })
            .collect();
    }
    let has_types = |id: ObjectId, types: &[crate::card::CardType]| {
        s.characteristics_arc(id)
            .is_some_and(|c| types.iter().all(|t| c.has_type(*t)))
    };
    let legal = choices.iter().any(|types| {
        untap.iter().all(|id| has_types(*id, types))
            && candidates.iter().all(|c| {
                untap.contains(c)
                    || optional.contains(c)
                    || !has_types(*c, types)
                    || limits
                        .iter()
                        .any(|l| l.among.contains(c) && count(&l.among) >= l.max as usize)
            })
    });
    if !legal {
        return invalid(crate::i18n::msg!("errors-untap-all"));
    }
    Ok(())
}

/// What may replace a permanent's untapping in its controller's untap step.
enum UntapReplacement {
    /// "If [it] would untap during its controller's untap step, [effect]
    /// instead": the effect, its controller and source.
    Instead(Box<crate::effect::Effect>, PlayerId, ObjectId),
    /// Rule 122.1d: "instead remove a stun counter from it".
    Stun,
}

/// Rules 614.1a / 616.1: "if [it] would untap during its controller's untap
/// step, instead ..." (`ProposedEvent::UntapsInUntapStep`), its controller
/// choosing between several such effects and a stun counter's (122.1d; alone,
/// `status` applies it). Returns whether the untapping was replaced.
fn untapping_replaced(s: &mut GameState, id: ObjectId) -> bool {
    use crate::ability::{Instead, ProposedEvent, StaticAbility};
    use crate::engine::replacement::{self, Applicable, EffectId};
    let applying = |s: &GameState| {
        replacement::static_replacements(s, None, |e| {
            matches!(e, ProposedEvent::UntapsInUntapStep { .. })
        })
        .into_iter()
        .filter_map(|(src, index, st)| match st {
            StaticAbility::Replace {
                event: ProposedEvent::UntapsInUntapStep { what },
                instead: Instead::Effect(effect),
            } if crate::engine::targets::object_matches(
                s,
                &what,
                id,
                Asker::new(src.controller, Some(src.id)),
            ) =>
            {
                Some(
                    Applicable::of_static(
                        src,
                        index,
                        UntapReplacement::Instead(effect, src.controller, src.id),
                    )
                    .with_side_effects(true),
                )
            }
            _ => None,
        })
        .collect::<Vec<_>>()
    };
    if s.cant_become_untapped(id) || applying(s).is_empty() {
        return false;
    }
    let Some(controller) = s.object(id).map(|o| o.controller) else {
        return false;
    };
    let stun = crate::object::CounterKind::stun();
    let mut replaced = false;
    replacement::apply_all(
        s,
        &mut replaced,
        controller,
        crate::target::Target::Object(id),
        |s, _| crate::i18n::msg!("replacement-event-untap", card = s.name_arg(id)),
        |s, replaced| {
            // Rule 614.6: once replaced, it isn't an untapping any more.
            if *replaced {
                return vec![];
            }
            let mut out = applying(s);
            if let Some(obj) = s.object(id)
                && obj.counter(&stun) > 0
            {
                out.push(
                    Applicable::new(
                        EffectId::StunCounters(id),
                        obj.counter_timestamp(&stun),
                        crate::i18n::msg!("replacement-label-stun-counter", card = obj.name_arg()),
                        UntapReplacement::Stun,
                    )
                    .with_side_effects(true),
                );
            }
            out
        },
        |s, replaced, kind| {
            *replaced = true;
            match kind {
                UntapReplacement::Stun => {
                    crate::engine::resolve::remove_counters(s, id, &stun, 1, None);
                }
                UntapReplacement::Instead(effect, controller, source) => {
                    let mut ctx = crate::state::ResolutionContext::new(controller, source);
                    ctx.roles = crate::state::Roles::about(crate::target::Target::Object(id));
                    crate::engine::resolve::execute(s, &effect, &ctx);
                }
            }
        },
    );
    replaced
}

/// Rule 502.3: "as you untap your permanents, return [these] to their owner's
/// hand" (`StaticAbility::ReturnsToHandAsYouUntap`): those of `ap`'s effects,
/// all at once with the untapping, whoever controls them now.
fn return_as_you_untap(s: &mut GameState, ap: PlayerId) {
    let returned: Vec<ObjectId> = {
        let s: &GameState = s;
        let _layers = s.layer_session();
        let rules: Vec<_> = s
            .player_statics_with_sources(ap, |st| {
                matches!(
                    st,
                    crate::ability::StaticAbility::ReturnsToHandAsYouUntap { .. }
                )
            })
            .into_iter()
            .filter_map(|(st, controller, source)| match st {
                crate::ability::StaticAbility::ReturnsToHandAsYouUntap { what } => {
                    Some((what, Asker::new(controller, source)))
                }
                _ => None,
            })
            .collect();
        s.permanents()
            .map(|o| o.id)
            .filter(|id| {
                rules
                    .iter()
                    .any(|(what, by)| crate::engine::targets::object_matches(s, what, *id, *by))
            })
            .collect()
    };
    for id in returned {
        if let Some(owner) = s.object(id).map(|o| o.owner) {
            zones::move_object(s, id, Zone::Hand(owner));
        }
    }
}

/// Rule 502.3: the chosen permanents untap simultaneously, then the rest of
/// the step.
fn finish_untap_step(s: &mut GameState, mut untap: Vec<ObjectId>) {
    let ap = s.turn.active_player;
    untap.retain(|id| !untapping_replaced(s, *id));
    // Rule 502.3 as extended by "untap [this] during each other player's
    // untap step": those permanents of the other players untap too.
    let others: Vec<ObjectId> = {
        let s: &GameState = s;
        let _layers = s.layer_session();
        s.static_sources()
            .filter(|src| src.controller != ap)
            .flat_map(|src| {
                s.active_statics(src).into_iter().filter_map(|st| match st {
                    crate::ability::StaticAbility::UntapDuringOtherPlayersUntapSteps { filter } => {
                        Some((filter, src.controller, src.id))
                    }
                    _ => None,
                })
            })
            .flat_map(|(filter, controller, src)| {
                s.permanents_controlled_by(controller)
                    .into_iter()
                    .filter(move |id| {
                        crate::engine::targets::object_matches(
                            s,
                            &filter,
                            *id,
                            Asker::new(controller, Some(src)),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    // Rule 502.3: "doesn't untap during its controller's untap step" says
    // nothing about another player's untap step, so it doesn't stop these.
    untap.extend(others);
    // Rule 502.3: untap (an event, for "becomes untapped" triggers; a stun
    // counter stops it, 122.1d).
    status::tap_and_untap(s, &[], &untap);
    return_as_you_untap(s, ap);
    // Rules 502.3 / 611.2a: "doesn't untap during [its controller's] next
    // untap step" ends with the step.
    end_untap_step_durations(s, ap, true);
    count_untap_steps(s, ap);
}

/// Rule 509.1: the next defending player declares blockers, or combat moves on.
pub(crate) fn next_blocker_decision(s: &mut GameState) -> Flow {
    if s.turn.blockers_pending.is_empty() {
        // Rules 508.3f / 509.3g: once blockers are declared, "attacks and
        // isn't blocked" triggers for each attacker nothing blocked.
        let unblocked: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.is_attacking() && !o.blocked)
            .map(|o| o.id)
            .collect();
        if !unblocked.is_empty() {
            triggers::fire(
                s,
                crate::event::GameEvent::Unblocked {
                    attackers: unblocked,
                },
            );
        }
        let ap = s.turn.active_player;
        return priority(s, ap);
    }
    let player = s.turn.blockers_pending.remove(0);
    s.pending = Some(blocker_decision(s, player));
    Flow::Stop
}

/// Rule 508.1a: `active` declares attackers, once another player has chosen
/// which they are if an effect says so ("you choose which creatures
/// attack": `StaticAbility::ChoosesOpponentsAttackers`).
pub(crate) fn attacker_decision(s: &GameState, active: PlayerId) -> Decision {
    let _layers = s.layer_session();
    let choosing = StaticAbility::ChoosesOpponentsAttackers;
    let chooser = s
        .static_sources()
        .filter(|src| src.controller != active && s.player(src.controller).in_game())
        .filter(|src| s.active_statics(src).contains(&choosing))
        .max_by_key(|src| src.timestamp)
        .map(|src| src.controller);
    let candidates: Vec<ObjectId> = match chooser {
        Some(_) => crate::queries::attack_options(s, active)
            .into_iter()
            .map(|o| o.attacker)
            .collect(),
        None => vec![],
    };
    match chooser {
        Some(player) if !candidates.is_empty() => Decision::ChooseAttackers {
            player,
            attacking: active,
            candidates,
        },
        _ => Decision::DeclareAttackers { player: active },
    }
}

/// Rule 509.1: who declares `defending`'s blockers: that player, or the
/// player an effect has choose them ("you choose how those creatures
/// block": `StaticAbility::ChoosesOpponentsBlocks`; "the attacking player
/// chooses": `AttackingPlayerChoosesBlocks`; the latest such effect).
pub(crate) fn blocker_decision(s: &GameState, defending: PlayerId) -> Decision {
    let piles = StaticAbility::BlockersInRandomPiles;
    let _layers = s.layer_session();
    if s.static_sources()
        .any(|src| s.active_statics(src).contains(&piles))
    {
        return Decision::DivideBlockers {
            player: defending,
            attackers: combat::attackers_of(s, defending),
        };
    }
    let declarer = s
        .static_sources()
        .flat_map(|src| {
            s.active_statics(src).into_iter().filter_map(|st| match st {
                StaticAbility::ChoosesOpponentsBlocks => Some((src.timestamp, src.controller)),
                StaticAbility::AttackingPlayerChoosesBlocks => {
                    Some((src.timestamp, s.turn.active_player))
                }
                _ => None,
            })
        })
        .filter(|(_, player)| *player != defending && s.player(*player).in_game())
        .max_by_key(|(timestamp, _)| *timestamp)
        .map(|(_, player)| player);
    match declarer {
        Some(player) => Decision::DeclareBlockers {
            player,
            defending: Some(defending),
            proposed: vec![],
        },
        None => Decision::declare_blockers(defending),
    }
}

/// Rule 514: cleanup step. 514.1 / 703.4n: discard to maximum hand size.
fn cleanup_step(s: &mut GameState) -> Flow {
    let ap = s.turn.active_player;
    let hand = s.player(ap).hand.len();
    // Rule 402.2: maximum hand size, unless an effect removes it.
    let max = s.max_hand_size(ap).unwrap_or(usize::MAX);
    if hand > max {
        let count = hand - max;
        let question = Decision::Discard { player: ap, count };
        let discarded = ask(s, question, Shown::Now, |s, answer| match answer {
            GameAction::ChooseObjects { objects, .. } => {
                check_cards_in_hand(s, ap, count, objects)?;
                Ok(objects.clone())
            }
            _ => Err(InvalidAction::NoDecisionPending),
        });
        for id in discarded.unwrap_or_default() {
            // Rule 514.1: a discard, so "whenever you discard" triggers (701.9).
            zones::discard(s, ap, id, None);
        }
        if stopped(s) {
            return Flow::Stop;
        }
    }
    finish_cleanup(s)
}

pub(crate) fn check_cards_in_hand(
    s: &GameState,
    player: PlayerId,
    count: usize,
    objects: &[ObjectId],
) -> Result<(), InvalidAction> {
    if objects.len() != count {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-exactly-cards", count = count),
        });
    }
    for (i, id) in objects.iter().enumerate() {
        if objects[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-chosen-twice", object = id.to_string()),
            });
        }
        if !s.player(player).hand.contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-not-in-hand", object = id.to_string()),
            });
        }
    }
    Ok(())
}

/// Rule 514.2's exception: the permanents "damage isn't removed from ...
/// during cleanup steps" applies to
/// (`StaticAbility::DamageNotRemovedDuringCleanup`).
fn damage_kept_in_cleanup(s: &GameState) -> Vec<ObjectId> {
    let _layers = s.layer_session();
    s.static_sources()
        .flat_map(|src| {
            s.active_statics(src)
                .into_iter()
                .filter_map(|st| match st {
                    crate::ability::StaticAbility::DamageNotRemovedDuringCleanup { filter } => {
                        Some(filter)
                    }
                    _ => None,
                })
                .flat_map(|filter| {
                    crate::engine::targets::matching_objects(
                        s,
                        &filter,
                        Asker::new(src.controller, Some(src.id)),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Rules 514.2 / 703.4p (damage and "this turn" effects end together) and
/// 514.3.
fn finish_cleanup(s: &mut GameState) -> Flow {
    let ap = s.turn.active_player;
    // Rule 514.2, less the permanents an effect says keep their damage.
    let kept = damage_kept_in_cleanup(s);
    for obj in s.objects.values_mut() {
        if kept.contains(&obj.id) {
            continue;
        }
        obj.damage = 0;
        obj.damage_by_source.clear();
        obj.deathtouch_damage = false;
    }
    // Rules 514.2 / 611.2a: effects "until end of turn", and "until the end
    // of" this player's next turn, end together.
    let turn = s.turn.number;
    zones::end_effects(s, |d| match d {
        Duration::UntilEndOfTurn
        | Duration::UntilEndOfCombat
        | Duration::ThroughAddedCombatPhase { .. } => true,
        Duration::WhileMatches { this_turn, .. } => *this_turn,
        Duration::UntilEndOfYourNextTurn { player, turn: from } => *player == ap && turn > *from,
        Duration::UntilEndOfNextTurn { turn: from } => turn > *from,
        _ => false,
    });
    crate::mechanics::turn_ended(s, ap, turn);
    // Rule 603.7b: delayed triggers "this turn" that didn't trigger expire,
    // and "until the end of your next turn" ones in that turn's cleanup
    // (514.2, 611.2a). So do those of a step of a player's next turn that
    // was skipped (500.11, 725.1): only that turn's step was meant.
    s.delayed_triggers.retain(|d| {
        use crate::state::DelayedAt;
        let next_turn_of = match &d.at {
            DelayedAt::WheneverUntilEndOfYourNextTurn(_)
            | DelayedAt::EndStepOfYourNextTurn
            | DelayedAt::StepOfYourNextTurn(_) => Some(d.controller),
            DelayedAt::StepOfNextTurnOf(_, crate::effect::PlayerRef::Specific(p)) => Some(*p),
            _ => None,
        };
        !d.this_turn && !(next_turn_of == Some(ap) && turn > d.created_turn)
    });
    // Rule 116.2c: "until end of turn, you may pay ..." ends.
    // One that stops a delayed triggered ability lasts as long as it
    // waits.
    let live: Vec<bool> = s
        .special_actions
        .iter()
        .map(|g| (g.stops.is_some() || g.ends.is_some()) && g.live(s))
        .collect();
    let mut live = live.into_iter();
    s.special_actions.retain(|_| live.next().unwrap_or(false));
    // Rule 611.2f: "the next spell you cast this turn" effects that found
    // no spell end with the turn.
    s.next_spell_effects.clear();
    // "Until end of turn, you don't lose this mana": the effect ends now,
    // and the pool empties as the step ends (500.4).
    for p in &mut s.players {
        for u in &mut p.mana_pool.units {
            u.persistent = false;
            // Rule 514.2: "when you spend this mana ... this turn", for mana
            // an effect keeps.
            if let Some(crate::mana::ManaRider::WhenSpent {
                this_turn: true, ..
            }) = u.rider
            {
                u.rider = None;
            }
        }
    }
    // Rule 611.2a: permanent effects on an object end when it leaves.
    let alive: Vec<ObjectId> = s.objects.keys().copied().collect();
    zones::end_effects_where(s, |e| {
        matches!(
            e.duration,
            Duration::Permanent
                | Duration::UntilCast(_)
                | Duration::WhileOnBattlefield(_)
                | Duration::WhileControlledBy { .. }
                | Duration::WhileMonarch(_)
                | Duration::WhileMatches { .. }
                | Duration::ThroughNextUntapStep(_)
                | Duration::ThroughNextUntapSteps { .. }
                | Duration::UntilNextUntapStep(_)
        ) && !e.affected.iter().any(|id| alive.contains(id))
            // What a player has isn't about an object.
            && !(e.affected.is_empty()
                && matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. }))
    });
    // Rule 514.3a: "at the beginning of the next cleanup step" abilities
    // trigger now; if anything happens, players get priority and another
    // cleanup step follows.
    triggers::fire(
        s,
        crate::event::GameEvent::StepBegan {
            step: Step::Cleanup,
            player: ap,
        },
    );
    triggers::queue_delayed(s, crate::state::DelayedAt::NextCleanup);
    let changed = sba::run(s);
    triggers::release_held(s);
    if changed || s.pending.is_some() || !s.pending_triggers.is_empty() {
        s.turn.repeat_cleanup = true;
        if s.pending.is_none() {
            give_priority(s, ap);
        }
        return Flow::Stop;
    }
    Flow::Continue
}
