use crate::ids::STEELSHAPERS_GIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Steelshaper's Gift: Search your library for an Equipment card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEELSHAPERS_GIFT, "Steelshaper's Gift", "{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Equipment"),
            1,
            CardDestination::Hand,
        ),
    )
}
