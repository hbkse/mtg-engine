use crate::ids::CIRCUITOUS_ROUTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Circuitous Route: Search your library for up to two basic land cards and/or Gate cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CIRCUITOUS_ROUTE, "Circuitous Route", "{3}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::basic_land_card_in_library(),
                ObjectFilter::card_in_library().subtype("Gate"),
            ]),
            2,
            CardDestination::BattlefieldTapped,
        ),
    )
}
