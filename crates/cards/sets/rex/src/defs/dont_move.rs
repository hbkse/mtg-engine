use crate::helpers::*;
use crate::ids::DONT_MOVE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Don't Move: Destroy all tapped creatures. Until your next turn, whenever a creature becomes tapped, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DONT_MOVE, "Don't Move", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().tapped(true))),
            // Rule 603.7b: a delayed triggered ability with a stated
            // duration.
            Effect::delayed(
                DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::becomes_tapped(
                    ObjectFilter::creature(),
                ))),
                Effect::Destroy(Objects::Triggering),
            ),
        ]),
    )
}
