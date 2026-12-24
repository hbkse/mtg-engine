use crate::ids::UNMARKED_GRAVE;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Unmarked Grave: Search your library for a nonlegendary card, put that card into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNMARKED_GRAVE, "Unmarked Grave", "{1}{B}").spell(
        vec![],
        // Rule 701.23b: a search for a stated quality may find nothing.
        Effect::search_library(
            ObjectFilter::card_in_library().not_supertype(Supertype::Legendary),
            1,
            CardDestination::Graveyard,
        ),
    )
}
