use crate::ids::BURIED_ALIVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Buried Alive: Search your library for up to three creature cards, put them into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURIED_ALIVE, "Buried Alive", "{2}{B}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Creature),
            3,
            CardDestination::Graveyard,
        ),
    )
}
