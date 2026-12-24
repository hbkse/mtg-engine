use crate::helpers::*;
use crate::ids::FLOW_OF_IDEAS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flow of Ideas: Draw a card for each Island you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOW_OF_IDEAS, "Flow of Ideas", "{5}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(ObjectFilter::permanent().subtype("Island").you_control()),
        },
    )
}
