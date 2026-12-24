use crate::ids::RESHAPE_THE_EARTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Reshape the Earth: Search your library for up to ten land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESHAPE_THE_EARTH, "Reshape the Earth", "{6}{G}{G}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Land),
            10,
            CardDestination::BattlefieldTapped,
        ),
    )
}
