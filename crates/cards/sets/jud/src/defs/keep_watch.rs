use crate::helpers::*;
use crate::ids::KEEP_WATCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Keep Watch: Draw a card for each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KEEP_WATCH, "Keep Watch", "{2}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(ObjectFilter::creature().attacking()),
        },
    )
}
