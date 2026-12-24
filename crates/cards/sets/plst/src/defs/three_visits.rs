use crate::ids::THREE_VISITS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Three Visits: Search your library for a Forest card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THREE_VISITS, "Three Visits", "{1}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Forest"),
            1,
            CardDestination::Battlefield,
        ),
    )
}
