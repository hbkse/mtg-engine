//! Turns, phases and steps added, skipped and ended, and the end of the game.

use super::super::Progress;
use super::super::context::{amount, players};
use super::{add_combat_and_main_phase, main_phase_number};
use crate::effect::Effect;
use crate::engine::zones;
use crate::i18n::msg;
use crate::state::{GameState, ResolutionContext};
use crate::zone::Zone;
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        Effect::SkipTurns { player, count } => {
            let n = amount(s, ctx, count).max(0) as u32;
            // Rule 614.10a: each skips one occurrence.
            for p in players(s, ctx, *player) {
                s.player_mut(p).turns_to_skip += n;
            }
        }
        Effect::SkipNextStep { player, step } => {
            // Rule 614.10a: each effect skips one occurrence.
            for p in players(s, ctx, *player) {
                s.player_mut(p).skip_next.push(*step);
            }
        }
        // Rule 725.2g: outside a combat phase nothing happens.
        Effect::EndTheCombatPhase if !crate::lookups::step_now(s, |step| step.in_combat()) => {}
        Effect::EndTheTurn | Effect::EndTheCombatPhase => {
            // Rules 725.1b / 725.2b: everything on the stack, including this
            // spell, is exiled, and the rest of its effects don't happen.
            if matches!(effect, Effect::EndTheTurn) {
                s.turn.end_turn_requested = true;
            } else {
                s.turn.end_combat_requested = true;
            }
            queue.clear();
            // Rules 725.1a / 725.2a: what has triggered but isn't on the
            // stack yet ceases to exist; what triggers from here on doesn't.
            s.pending_triggers.clear();
            if s.object(ctx.source).is_some_and(|o| o.zone == Zone::Stack) {
                zones::move_object(s, ctx.source, Zone::Exile);
            }
        }
        Effect::AdditionalStep(crate::effect::AdditionalStep { step, player }) => {
            // Rule 500.10a: a player gets a step only on their own turn.
            // It comes after this one, whichever it is.
            crate::lookups::step_now(s, |step| step);
            if players(s, ctx, *player).contains(&s.turn.active_player) {
                s.turn.extra_steps.push(*step);
                s.log(msg!(
                    "log-additional-step",
                    step = crate::engine::log::step(*step)
                ));
            }
        }
        Effect::AdditionalStepsAfterPhase { step, count } => {
            // Rule 500.10a: "you get" steps only on your own turn.
            let n = amount(s, ctx, count).max(0);
            let then = crate::lookups::step_now(s, |step| step.after_phase());
            if s.turn.active_player == ctx.controller
                && n > 0
                && let Some(then) = then
            {
                // Rule 500.10: each step's phase comes directly after this
                // phase (500.8: the most recently created first), then the
                // turn goes on as it would have.
                if s.turn.phases_after.is_empty() {
                    s.turn.phases_after.push(then);
                }
                for _ in 0..n {
                    s.turn.phases_after.push(*step);
                }
                s.log(msg!(
                    "log-additional-steps",
                    count = n,
                    step = crate::engine::log::step(*step)
                ));
            }
        }
        Effect::SkipNextCombatPhase(skip) => {
            // Rule 614.10a: each effect skips one occurrence.
            for p in players(s, ctx, skip.player) {
                let player = s.player_mut(p);
                if skip.this_turn {
                    player.combat_phases_to_skip_this_turn += 1;
                } else {
                    player.combat_phases_to_skip += 1;
                }
            }
        }
        // Rules 500.8 / 508.1c.
        Effect::AdditionalCombatPhase { only } => {
            let only = only.as_ref().map(|attackers| ctx.capture(s, attackers));
            add_combat_phase(s, only);
        }
        // Rule 500.8.
        Effect::AdditionalBeginningPhase => {
            add_phase(s, crate::turn::Step::Untap);
        }
        // Rule 500.8: the phases come directly after this main phase (or a
        // given one of this turn), the most recently created first; then
        // the turn goes on as it would have after that main phase.
        Effect::AdditionalCombatAndMainPhase { after_main_phase } => {
            crate::lookups::step_now(s, |step| step.is_main());
            let now = main_phase_number(s);
            let after = after_main_phase.unwrap_or(now);
            if s.turn.step.is_main() && now == after {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                add_combat_and_main_phase(s, id);
            } else if now < after {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                s.turn.phases_after_main_phase.push((after, id));
            }
        }
        Effect::ExtraTurn { player, rules } => {
            // Rule 500.7: added directly after this turn, one at a time;
            // the most recently created is taken first.
            for p in players(s, ctx, *player) {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                s.turn.extra_turns.push(crate::turn::ExtraTurn {
                    player: p,
                    rules: rules.clone(),
                    id,
                });
                s.log(msg!("log-extra-turn", player = s.player_arg(p)));
            }
        }
        // Rule 500.7: added as that player's next turn begins (`start_turn`).
        Effect::ExtraTurnAfterNextTurn(player) => {
            for p in players(s, ctx, *player) {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                s.turn
                    .extra_turns_after_next
                    .push(crate::turn::ExtraTurnAfterNext {
                        after: p,
                        turn: crate::turn::ExtraTurn {
                            player: p,
                            rules: vec![],
                            id,
                        },
                    });
                s.log(msg!("log-extra-turn-after-next", player = s.player_arg(p)));
            }
        }
        Effect::LoseGame { player } => {
            // Rule 104.3e: an effect makes a player lose.
            for p in players(s, ctx, *player) {
                crate::engine::sba::lose_game(s, p);
            }
        }
        // Rule 104.2b: an effect makes a player win.
        Effect::WinGame { player } => {
            for p in players(s, ctx, *player) {
                crate::engine::sba::win_game(s, p);
            }
        }
        Effect::DrawGame => crate::engine::sba::draw_game(s),
        // Rules 104.6 / 728.1.
        Effect::RestartGame {
            leaving_in_exile,
            then,
        } => crate::engine::restart::restart(s, ctx, leaving_in_exile, then),
        // Rule 732.1.
        Effect::SetDayNight(to) => crate::mechanics::day_night::become_(s, *to),
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 500.8: an additional combat phase directly after this phase (the
/// most recently created first), with its identity
/// (`TurnState::extra_combat_ids`) and attack restriction
/// (`TurnState::extra_combat_attackers`, 508.1c). It is one of the phases
/// added after this one (`TurnState::phases_after`), so it keeps its place
/// among the others whatever created them; then the turn goes on as it
/// would have after this phase. (The ending phase has no phase after it
/// in this turn to come before.)
fn add_combat_phase(s: &mut GameState, attackers: Option<crate::target::ObjectFilter>) {
    if add_phase(s, crate::turn::Step::BeginningOfCombat) {
        push_added_combat(s, attackers);
    }
}

/// Rule 500.8: an additional phase, the one that begins with the step
/// `first`, directly after this phase. Whether there is one: not after the
/// ending phase.
fn add_phase(s: &mut GameState, first: crate::turn::Step) -> bool {
    let Some(then) = crate::lookups::step_now(s, |step| step.after_phase()) else {
        return false;
    };
    if s.turn.phases_after.is_empty() {
        s.turn.phases_after.push(then);
    }
    s.turn.phases_after.push(first);
    true
}

/// Rules 500.8 / 508.1c: the identity and attack restriction of the
/// additional combat phase just put in `TurnState::phases_after`.
fn push_added_combat(s: &mut GameState, attackers: Option<crate::target::ObjectFilter>) {
    let id = s.next_timestamp;
    s.next_timestamp += 1;
    s.turn.extra_combat_ids.push(id);
    s.turn.extra_combat_attackers.push(attackers);
}
