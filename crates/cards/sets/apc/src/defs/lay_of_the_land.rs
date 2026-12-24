use crate::helpers::*;
use crate::ids::LAY_OF_THE_LAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Lay of the Land: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAY_OF_THE_LAND, "Lay of the Land", "{G}")
        .spell(vec![], search_basic_lands(1, CardDestination::Hand))
}
