use crate::ids::WORLDLY_TUTOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Worldly Tutor: Search your library for a creature card, reveal it, then shuffle and put the card on top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORLDLY_TUTOR, "Worldly Tutor", "{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Creature),
            1,
            CardDestination::TopOfLibrary,
        ),
    )
}
