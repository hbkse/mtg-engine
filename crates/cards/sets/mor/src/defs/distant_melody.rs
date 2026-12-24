use crate::helpers::*;
use crate::ids::DISTANT_MELODY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Distant Melody: Choose a creature type. Draw a card for each permanent you control of that type.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTANT_MELODY, "Distant Melody", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            // Rule 109.2: permanents, kindred ones included.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::permanent().chosen_type().you_control()),
            },
        ]),
    )
}
