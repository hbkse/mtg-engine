use crate::ids::LOYAL_TUTOR;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Loyal Tutor: Search your library for a planeswalker card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOYAL_TUTOR, "Loyal Tutor", "{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(Planeswalker),
            1,
            CardDestination::TopOfLibrary,
        ),
    )
}
