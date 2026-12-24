use crate::ids::CATERAN_SUMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Cateran Summons: Search your library for a Mercenary card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CATERAN_SUMMONS, "Cateran Summons", "{B}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Mercenary"),
            1,
            CardDestination::Hand,
        ),
    )
}
