//! Explore (keyword action 701.44): the permanent's controller reveals the
//! top card of their library; a land card goes to their hand, otherwise
//! they put a +1/+1 counter on the exploring permanent and may put the card
//! into their graveyard.
//!
//! `Effect::Explore` does it for any permanents, one at a time
//! (`Effect::ExploreOne`), each a replaceable event
//! (`ProposedEvent::Explore`, 614.1a: "if a creature you control would
//! explore, instead you scry 1, then that creature explores"), ending in
//! `GameEvent::Explored` (701.44b: it explored even if some or all of it was
//! impossible), which "whenever a creature you control explores [a land
//! card]" watches ([`Trigger::explores`], [`Trigger::explores_card`]).
//! Rule 701.44c: a permanent no longer on the battlefield explores by its
//! last known information (its last controller reveals; there's nothing to
//! put the counter on, 400.7).

use crate::ability::Trigger;
use crate::effect::{Effect, Objects};
use crate::engine::replacement;
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Effect {
    /// "[This permanent] explores" (rule 701.44a).
    pub fn explore() -> Effect {
        Effect::explores(Objects::This)
    }

    /// "[These permanents] explore" (rule 701.44a): "target creature you
    /// control explores".
    pub fn explores(what: Objects) -> Effect {
        Effect::Explore { what }
    }
}

impl Trigger {
    /// "Whenever [filter] explores" (rule 701.44b): the exploring permanent is
    /// `Objects::Triggering` (judged as it is, or as it last existed), its
    /// controller `PlayerRef::Triggering`.
    pub fn explores(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Explored).object(what))
    }

    /// "Whenever [filter] explores a land card" (`land`) / "a nonland card"
    /// (rule 701.44a: the card revealed).
    pub fn explores_card(what: ObjectFilter, land: bool) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Explored)
                .object(what)
                .with(EventPredicate::ExploredLand(land)),
        )
    }
}

/// Rule 614.1a: the replacement effects that apply to `object` (controlled
/// by `player`) exploring, in the order of rule 616.1, each once (614.5):
/// the effects to follow first, each with its controller and source.
pub(crate) fn replacements(
    s: &mut GameState,
    object: ObjectId,
    player: PlayerId,
) -> Vec<replacement::InsteadStep> {
    replacement::effects_then_event(s, object, player, "explores", |event| match event {
        crate::ability::ProposedEvent::Explore { what } => Some(what),
        _ => None,
    })
}
