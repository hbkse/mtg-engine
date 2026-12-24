use crate::ids::MAP_THE_FRONTIER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Map the Frontier: Search your library for up to two basic land cards and/or Desert cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAP_THE_FRONTIER, "Map the Frontier", "{3}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::basic_land_card_in_library(),
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .subtype("Desert"),
            ]),
            2,
            CardDestination::BattlefieldTapped,
        ),
    )
}
