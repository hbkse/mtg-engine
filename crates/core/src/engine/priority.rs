//! Priority (rule 117).
//!
//! Rules implemented here:
//! - 117.1: the player with priority may cast spells, activate abilities and
//!   take special actions; `engine::apply` refuses those actions from anyone
//!   else. 117.1a-c are the timing rules in `casting`; 117.1d is why mana
//!   abilities can also be activated while paying a cost (`Payment`).
//! - 117.2: triggered abilities (117.2a), state-based actions (117.2d) and
//!   turn-based actions (117.2c, in `turn`) are handled by the game, not by a
//!   player with priority; static abilities (117.2b) apply continuously in
//!   `GameState`'s characteristic lookups.
//! - 117.2e: no player has priority while something resolves (`priority` is
//!   cleared before `resolve`).
//! - 117.3a: the active player gets priority at the start of a step after
//!   turn-based actions and "beginning of" triggers; 117.3b after resolution;
//!   117.3c after an action; 117.3d passing hands priority to the next player.
//! - 117.4 and 500.2: all players passing in succession resolves the top of
//!   the stack (608.1) or ends the step.
//! - 117.5: each time a player would receive priority, state-based actions
//!   are performed and triggers are put on the stack until nothing changes.
//! - 117.7: a spell cast in response resolves first because the stack is
//!   last in, first out.

use crate::engine::{resolve, sba, triggers, turn, zones};
use crate::error::InvalidAction;
use crate::ids::PlayerId;
use crate::state::GameState;
use crate::target::Target;

/// Gives `player` priority. Rule 117.5: first, state-based actions are
/// performed and triggered abilities are put on the stack, repeating until
/// nothing more happens. Either of those may ask a player something (`ask`).
pub(crate) fn give_priority(s: &mut GameState, player: PlayerId) {
    s.priority = None;
    // Rule 608.2n: nothing is resolving any more. An ability that a spell or
    // ability on the stack targets is remembered as it was (608.2h).
    if let Some(entry) = s.resolving_ability.take()
        && let Some(id) = entry.ability_id
        && (s.stack.iter()).any(|e| e.targets.contains(&Target::Object(id)))
    {
        s.left_stack.push(*entry);
    }
    // Rule 701.20a: whatever revealed a card, or let a player look at one,
    // is complete once a player would receive priority.
    crate::visibility::effects_complete(s);
    loop {
        if s.is_finished() || s.pending.is_some() {
            return;
        }
        // Rule 614.12a: a permanent waiting on its "as this enters" choice
        // gets it before anything else happens.
        if !s.entering.is_empty() {
            zones::finish_entering(s);
            continue;
        }
        // Rule 506.4: a creature in combat that stopped being one leaves it.
        crate::engine::combat::remove_noncreatures_from_combat(s);
        // Player designations static abilities give "any time" a condition
        // holds (storied, 702.195a), before state triggers are checked
        // (702.195c).
        crate::mechanics::player_designations(s);
        // Rule 610.3: cards exiled "until" an event come back right after it.
        let mut changed = zones::return_until_exiled(s);
        changed |= sba::run(s);
        changed |= zones::return_until_exiled(s);
        if s.is_finished() || s.pending.is_some() {
            return;
        }
        // Rule 603.8: state triggers are checked along with state-based
        // actions.
        changed |= triggers::check_state_triggers(s);
        // Rule 603.10: what the last events triggered is settled now.
        triggers::release_held(s);
        if !s.pending_triggers.is_empty() {
            triggers::put_on_stack(s);
            changed = true;
            if s.pending.is_some() {
                return;
            }
        }
        if changed {
            s.consecutive_passes = 0;
        } else {
            break;
        }
    }
    s.priority = Some(player);
}

/// Rule 117.4: when all players pass in succession, the top of the stack
/// resolves; if the stack is empty, the step or phase ends instead.
pub(crate) fn pass_priority(s: &mut GameState, player: PlayerId) -> Result<(), InvalidAction> {
    s.consecutive_passes += 1;
    let n = s.players_in_game().count();
    if s.consecutive_passes >= n {
        s.consecutive_passes = 0;
        if let Some(entry) = s.stack.pop() {
            // Rules 608.1 / 117.2e: the top of the stack resolves; nobody has
            // priority meanwhile.
            s.priority = None;
            let ability = entry.ability_id;
            // Rule 608.2n: an ability stays on the stack until it has
            // resolved.
            s.resolving_ability = ability.map(|_| Box::new(entry.clone()));
            resolve::resolve(s, entry);
            // Rule 701.20a: cards revealed to activate it stop being revealed.
            if let Some(id) = ability {
                crate::visibility::spell_left_stack(s, id);
            }
            if turn::end_turn_if_requested(s) {
                return Ok(());
            }
            // Rule 608.2d: resolution may be waiting on a player's choice.
            if !s.is_finished() && s.pending.is_none() {
                // Rule 117.3b: the active player receives priority after resolution.
                give_priority(s, s.turn.active_player);
            }
        } else {
            // Rule 500.2: the step ends only when all pass with an empty stack.
            turn::advance_step(s);
        }
    } else {
        // Rule 117.3d: the next player in turn order receives priority.
        let next = s.next_player_in_game(player);
        give_priority(s, next);
    }
    Ok(())
}
