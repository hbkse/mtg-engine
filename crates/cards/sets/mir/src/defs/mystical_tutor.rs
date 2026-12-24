use crate::ids::MYSTICAL_TUTOR;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Mystical Tutor: Search your library for an instant or sorcery card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTICAL_TUTOR, "Mystical Tutor", "{U}").spell(
        vec![],
        // Rule 701.23a: searching for a card with a stated quality may fail
        // to find one.
        Effect::search_library(
            ObjectFilter::card_in_library().any_type(&[Instant, Sorcery]),
            1,
            CardDestination::TopOfLibrary,
        ),
    )
}
