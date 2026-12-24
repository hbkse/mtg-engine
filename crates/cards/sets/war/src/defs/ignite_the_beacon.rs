use crate::ids::IGNITE_THE_BEACON;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ignite the Beacon: Search your library for up to two planeswalker cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IGNITE_THE_BEACON, "Ignite the Beacon", "{4}{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
            2,
            CardDestination::Hand,
        ),
    )
}
