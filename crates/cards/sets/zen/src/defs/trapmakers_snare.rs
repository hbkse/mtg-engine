use crate::ids::TRAPMAKERS_SNARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Trapmaker's Snare: Search your library for a Trap card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAPMAKERS_SNARE, "Trapmaker's Snare", "{1}{U}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Trap"),
            1,
            CardDestination::Hand,
        ),
    )
}
