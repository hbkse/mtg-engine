use crate::ids::ENTOMB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Entomb: Search your library for a card, put that card into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENTOMB, "Entomb", "{B}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library(),
            1,
            CardDestination::Graveyard,
        ),
    )
}
