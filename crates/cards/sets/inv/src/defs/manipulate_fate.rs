use crate::ids::MANIPULATE_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Manipulate Fate: Search your library for three cards, exile them, then shuffle.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANIPULATE_FATE, "Manipulate Fate", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library(), 3, CardDestination::Exile),
            Effect::draw(1),
        ]),
    )
}
