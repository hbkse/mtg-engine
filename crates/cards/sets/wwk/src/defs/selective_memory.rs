use crate::ids::SELECTIVE_MEMORY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Selective Memory: Search your library for any number of nonland cards, exile them, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SELECTIVE_MEMORY, "Selective Memory", "{3}{U}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().not_type(CardType::Land),
            u32::MAX,
            CardDestination::Exile,
        ),
    )
}
