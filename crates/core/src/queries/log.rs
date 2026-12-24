//! The last `apply` call's log and replacement-order choices in words:
//! the state keeps them as messages (`GameState::log`,
//! `GameState::replacement_choices`), rendered here in the calling
//! thread's language.

use crate::state::GameState;
use serde::{Deserialize, Serialize};

/// The log entries of the `apply` call that returned `state`
/// (`GameState::log`), oldest first, in this thread's language: a client
/// appends them to the history it shows (the state keeps no more).
pub fn log_text(state: &GameState) -> Vec<String> {
    state.log.iter().map(|entry| entry.render()).collect()
}

/// A choice of the order of replacement effects
/// (`GameState::replacement_choices`) in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ReplacementChoiceText {
    /// What the event is (`ReplacementChoice::event`).
    pub event: String,
    /// Each effect, in the choice's order of `effects`
    /// (`ReplacementEffectRef::description`).
    pub effects: Vec<String>,
}

/// The replacement-order choices of the last `apply` call
/// (`GameState::replacement_choices`), in the same order, in this thread's
/// language.
pub fn replacement_choice_text(state: &GameState) -> Vec<ReplacementChoiceText> {
    state
        .replacement_choices
        .iter()
        .map(|c| ReplacementChoiceText {
            event: c.event.render(),
            effects: c.effects.iter().map(|e| e.description.render()).collect(),
        })
        .collect()
}
