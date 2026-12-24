use crate::helpers::*;
use crate::ids::FLOW_OF_KNOWLEDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flow of Knowledge: Draw a card for each Island you control, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLOW_OF_KNOWLEDGE, "Flow of Knowledge", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::permanent().subtype("Island").you_control()),
            },
            discard(2),
        ]),
    )
}
