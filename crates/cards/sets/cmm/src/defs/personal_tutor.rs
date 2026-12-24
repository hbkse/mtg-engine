use crate::ids::PERSONAL_TUTOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Personal Tutor: Search your library for a sorcery card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PERSONAL_TUTOR, "Personal Tutor", "{U}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Sorcery),
            1,
            CardDestination::TopOfLibrary,
        ),
    )
}
