use crate::ids::CALL_THE_GATEWATCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Call the Gatewatch: Search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_THE_GATEWATCH, "Call the Gatewatch", "{2}{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(mtg_engine_core::card::CardType::Planeswalker),
            1,
            CardDestination::Hand,
        ),
    )
}
