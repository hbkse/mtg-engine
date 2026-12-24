use crate::helpers::*;
use crate::ids::UNTAMED_WILDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Untamed Wilds: Search your library for a basic land card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNTAMED_WILDS, "Untamed Wilds", "{2}{G}")
        .spell(vec![], search_basic_lands(1, CardDestination::Battlefield))
}
