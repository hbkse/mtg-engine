use crate::helpers::*;
use crate::ids::SEARCH_FOR_TOMORROW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Search for Tomorrow: Search your library for a basic land card, put it onto the battlefield, then shuffle.
// Suspend 2—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEARCH_FOR_TOMORROW, "Search for Tomorrow", "{2}{G}")
        .spell(vec![], search_basic_lands(1, CardDestination::Battlefield))
        .suspend(2, "{G}")
}
