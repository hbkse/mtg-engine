use crate::ids::THALIAS_LANCERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Thalia's Lancers: First strike
// When this creature enters, you may search your library for a legendary card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALIAS_LANCERS,
        "Thalia's Lancers",
        "{3}{W}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().supertype(Supertype::Legendary),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for a legendary card, reveal it, put it into your hand, then shuffle."),
    )
}
