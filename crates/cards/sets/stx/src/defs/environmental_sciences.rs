use crate::ids::ENVIRONMENTAL_SCIENCES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Environmental Sciences: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENVIRONMENTAL_SCIENCES, "Environmental Sciences", "{2}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::Hand,
                ),
                Effect::gain_life(2),
            ]),
        )
}
