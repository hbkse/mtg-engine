use crate::ids::ENLIGHTENED_TUTOR;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Enlightened Tutor: Search your library for an artifact or enchantment card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENLIGHTENED_TUTOR, "Enlightened Tutor", "{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_type(&[Artifact, Enchantment]),
            1,
            CardDestination::TopOfLibrary,
        ),
    )
}
