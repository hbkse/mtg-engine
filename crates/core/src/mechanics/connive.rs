//! Connive (keyword action 701.50): the permanent's controller draws,
//! discards, and puts a +1/+1 counter on it for each nonland card
//! discarded. `Effect::Connive` does it for any permanents (701.50a-f: last
//! known information, APNAP order, connive N, connive 0), one at a time
//! (`Effect::ConniveOne`), each a replaceable event
//! (`ProposedEvent::Connive`), ending in `GameEvent::Connived`.

use crate::ability::ProposedEvent;
use crate::effect::{Amount, Effect, Objects};
use crate::engine::replacement;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;

impl Effect {
    /// "[This permanent] connives" (rule 701.50a).
    pub fn connive() -> Effect {
        Effect::connive_objects(Objects::This)
    }

    /// "[These permanents] connive" (rule 701.50a): "target creature you
    /// control connives".
    pub fn connive_objects(what: Objects) -> Effect {
        Effect::Connive {
            what,
            count: Amount::Fixed(1),
        }
    }

    /// "[This permanent] connives N" (rule 701.50d; 701.50e: conniving
    /// 0 does nothing at all).
    pub fn connive_n(n: u32) -> Effect {
        Effect::connive_objects_n(Objects::This, Amount::Fixed(n as i32))
    }

    /// "[These permanents] connive N" (rule 701.50d).
    pub fn connive_objects_n(what: Objects, n: Amount) -> Effect {
        Effect::Connive { what, count: n }
    }
}

/// Rule 614.1a: the replacement effects that apply to `object` (controlled
/// by `player`) conniving, in the order of rule 616.1, each once (614.5):
/// the effects to follow first, each with its controller and source.
pub(crate) fn replacements(
    s: &mut GameState,
    object: ObjectId,
    player: PlayerId,
) -> Vec<replacement::InsteadStep> {
    replacement::effects_then_event(s, object, player, "connives", |event| match event {
        ProposedEvent::Connive { what } => Some(what),
        _ => None,
    })
}
