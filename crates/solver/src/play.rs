//! The client's play loop: applying the
//! player's action with the opponent passing automatically, answering the
//! opponent's decisions by the fixed policy (`settle`), holding the game at
//! the deadline (the end of your end step) and judging the outcome.

use mtg_engine_core::state::{Decision, GameStatus};
use mtg_engine_core::turn::Step;
use mtg_engine_core::{ApplyFlags, GameAction, GameState, InvalidAction, ObjectId, PlayerId};
use serde::{Deserialize, Serialize};

use crate::blocking::{opponent_declares_blocks, sensible_assignment};

pub const YOU: PlayerId = PlayerId(0);
pub const OPP: PlayerId = PlayerId(1);

/// `apply`, adding to the game's card table any definition it asks for
/// (`apply_with_cards` from the registry), as the WebAssembly bindings do.
pub fn apply(
    s: &GameState,
    action: GameAction,
    flags: &ApplyFlags,
) -> Result<GameState, InvalidAction> {
    let _t = crate::prof::time(16);
    mtg_engine_core::apply_with_cards(s, action, flags, &mtg_engine_core::card_table::Registry)
}

/// The opponent never gets priority: the engine passes it for them.
pub fn flags() -> ApplyFlags {
    ApplyFlags::auto_pass(&[OPP])
}

pub fn is_over(s: &GameState) -> bool {
    matches!(s.status, GameStatus::Finished { .. })
}

/// Turn steps in order.
pub fn step_index(step: Step) -> usize {
    match step {
        Step::Untap => 0,
        Step::Upkeep => 1,
        Step::Draw => 2,
        Step::PrecombatMain => 3,
        Step::BeginningOfCombat => 4,
        Step::DeclareAttackers => 5,
        Step::DeclareBlockers => 6,
        Step::FirstStrikeCombatDamage => 7,
        Step::CombatDamage => 8,
        Step::EndOfCombat => 9,
        Step::PostcombatMain => 10,
        Step::End => 11,
        Step::Cleanup => 12,
    }
}

/// Whether `s` has reached the deadline: the cleanup step of `start`'s
/// turn, or any later turn.
pub fn past_deadline(start: &GameState, s: &GameState) -> bool {
    s.turn.number > start.turn.number || step_index(s.turn.step) >= step_index(Step::Cleanup)
}

/// A step of a line: an engine action, or a reorder of triggered abilities
/// that triggered together (`OrderTriggers`, a client step: rule 603.3b).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum LineStep {
    Order {
        #[serde(rename = "OrderTriggers")]
        order_triggers: OrderTriggers,
    },
    Action(GameAction),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderTriggers {
    pub player: PlayerId,
    /// The group's ability ids, the first to resolve first.
    pub order: Vec<ObjectId>,
}

/// Why a step couldn't be played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The engine refused the player's action (or a reorder that isn't one).
    Illegal(String),
    /// The opponent's fixed answer failed (the client's would too).
    Settle(String),
    /// The opponent was asked a decision other than blocks, damage division
    /// or "may skip a step", which has no fixed answer here. Or a decision
    /// the player makes for them, controlling them (rule 724.5).
    OpponentAsked(String),
}

/// The state after a step, as the client judges it.
#[derive(Clone, Debug)]
pub enum After {
    /// The game goes on (or has ended: see [`outcome`]).
    State(Box<GameState>),
    /// The step took the game past the deadline: the client keeps the state
    /// before it, judged lost.
    Held,
}

/// Answers the opponent's decisions by the fixed policy.
pub fn settle(state: GameState) -> Result<GameState, Refused> {
    let mut s = state;
    for _ in 0..10 {
        let Some(d) = &s.pending else { break };
        if d.player() != OPP {
            break;
        }
        // Rule 724.5: the player controlling the opponent decides (a client
        // asks them), which the search doesn't try.
        if s.decides_for(OPP) != OPP {
            return Err(Refused::OpponentAsked(format!(
                "{} while the player controls them",
                decision_kind(d)
            )));
        }
        s = match d {
            Decision::DeclareBlockers { .. } => {
                opponent_declares_blocks(&s).map_err(Refused::Settle)?
            }
            // The opponent never skips a step they may skip (614.10b).
            Decision::MaySkipStep { .. } => apply(
                &s,
                GameAction::ChooseOption {
                    player: OPP,
                    option: 0,
                },
                &flags(),
            )
            .map_err(|e| Refused::Settle(e.to_string()))?,
            // A creature of theirs blocking several attackers (510.1d), or
            // one of yours that a creature with banding blocks (702.22j).
            Decision::AssignCombatDamage { .. } => apply(
                &s,
                GameAction::AssignCombatDamage {
                    player: OPP,
                    assignment: sensible_assignment(&s, d),
                },
                &flags(),
            )
            .map_err(|e| Refused::Settle(e.to_string()))?,
            other => return Err(Refused::OpponentAsked(decision_kind(other))),
        };
    }
    Ok(s)
}

/// A decision's kind, for reports ("EffectChoice Scry").
pub fn decision_kind(d: &Decision) -> String {
    let v = serde_json::to_value(d).unwrap_or_default();
    let Some((kind, body)) = v.as_object().and_then(|o| o.iter().next()) else {
        return "?".into();
    };
    if kind == "EffectChoice" || kind == "ReplacementEffectChoice" {
        let choice = &body["choice"];
        let inner = choice
            .as_str()
            .map(str::to_string)
            .or_else(|| choice.as_object().and_then(|o| o.keys().next().cloned()))
            .unwrap_or_default();
        return format!("{kind} {inner}");
    }
    kind.clone()
}

/// The player's action applied
/// with the opponent auto-passing, then `settle`, held at the deadline.
pub fn act(state: &GameState, action: &GameAction) -> Result<After, Refused> {
    let after =
        apply(state, action.clone(), &flags()).map_err(|e| Refused::Illegal(e.to_string()))?;
    let after = settle(after)?;
    Ok(hold_at_deadline(state, after))
}

/// `after`, unless the move from `before` took the game
/// past the deadline.
pub fn hold_at_deadline(before: &GameState, after: GameState) -> After {
    if past_deadline(before, before) || !past_deadline(before, &after) {
        After::State(Box::new(after))
    } else {
        After::Held
    }
}

/// One step of a line: an action or a reorder.
pub fn play_step(state: &GameState, step: &LineStep) -> Result<After, Refused> {
    match step {
        LineStep::Action(a) => act(state, a),
        LineStep::Order { order_triggers } => order_triggers_in(state, order_triggers)
            .map(|s| After::State(Box::new(s)))
            .map_err(Refused::Illegal),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Outcome {
    Playing,
    Won,
    Lost,
}

/// Won when the opponent loses before the deadline.
pub fn outcome(start: &GameState, s: &GameState) -> Outcome {
    if past_deadline(start, s) {
        return Outcome::Lost;
    }
    match &s.status {
        GameStatus::Finished { winner } if *winner == Some(YOU) => Outcome::Won,
        GameStatus::Finished { .. } => Outcome::Lost,
        _ => Outcome::Playing,
    }
}

/// The player's groups of triggered abilities that may be reordered now,
/// each as its stack indices, bottom first.
pub fn trigger_groups(s: &GameState, player: PlayerId) -> Vec<Vec<usize>> {
    if !s.pending_triggers.is_empty() {
        return vec![];
    }
    let mut groups: Vec<(u32, Vec<usize>)> = vec![];
    for (i, e) in s.stack.iter().enumerate() {
        let (Some(batch), Some(_)) = (e.trigger_batch, e.ability_id) else {
            continue;
        };
        if e.controller != player {
            continue;
        }
        match groups.iter_mut().find(|(b, _)| *b == batch) {
            Some((_, g)) => g.push(i),
            None => groups.push((batch, vec![i])),
        }
    }
    groups
        .into_iter()
        .map(|(_, g)| g)
        .filter(|g| g.len() > 1)
        .collect()
}

/// A group's ability ids, the first to resolve first.
pub fn resolve_order(s: &GameState, group: &[usize]) -> Vec<ObjectId> {
    group
        .iter()
        .rev()
        .filter_map(|&i| s.stack[i].ability_id)
        .collect()
}

/// `s` with one of the player's groups put in `order`.
pub fn order_triggers_in(s: &GameState, o: &OrderTriggers) -> Result<GameState, String> {
    let groups = trigger_groups(s, o.player);
    let group = groups.iter().find(|g| {
        g.iter()
            .any(|&i| s.stack[i].ability_id == o.order.first().copied())
    });
    let ids = group.map(|g| resolve_order(s, g)).unwrap_or_default();
    let distinct: std::collections::BTreeSet<_> = o.order.iter().collect();
    let Some(group) = group else {
        return Err("those triggered abilities can't be put in that order now".into());
    };
    if o.order.len() != ids.len()
        || distinct.len() != o.order.len()
        || !o.order.iter().all(|id| ids.contains(id))
    {
        return Err("those triggered abilities can't be put in that order now".into());
    }
    let mut next = s.clone();
    for (k, id) in o.order.iter().rev().enumerate() {
        let entry = s
            .stack
            .iter()
            .find(|e| e.ability_id == Some(*id))
            .expect("checked above")
            .clone();
        next.stack[group[k]] = entry;
    }
    Ok(next)
}

/// Replays a line from the (settled) start by the replay rule:
/// the state it ends in, or the index of the step that failed and why.
pub fn replay(start: &GameState, steps: &[LineStep]) -> Result<GameState, (usize, String)> {
    let mut s = start.clone();
    for (i, step) in steps.iter().enumerate() {
        if is_over(&s) {
            return Err((i, "the game is already over".into()));
        }
        match play_step(&s, step) {
            Ok(After::State(next)) => s = *next,
            Ok(After::Held) => return Err((i, "held at the deadline".into())),
            Err(e) => return Err((i, format!("{e:?}"))),
        }
    }
    Ok(s)
}
