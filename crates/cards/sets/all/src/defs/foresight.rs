use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::FORESIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Foresight: Search your library for three cards, exile them, then shuffle.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORESIGHT, "Foresight", "{1}{U}").spell(
        vec![],
        then_draw_next_upkeep(Effect::search_library(
            ObjectFilter::card_in_library(),
            3,
            CardDestination::Exile,
        )),
    )
}
