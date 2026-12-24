use crate::ids::OPEN_THE_GATES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Open the Gates: Search your library for a basic land card or Gate card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OPEN_THE_GATES, "Open the Gates", "{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::basic_land_card_in_library(),
                ObjectFilter::card_in_library().subtype("Gate"),
            ]),
            1,
            CardDestination::Hand,
        ),
    )
}
