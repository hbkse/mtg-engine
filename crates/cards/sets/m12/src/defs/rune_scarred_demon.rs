use crate::ids::RUNE_SCARRED_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Rune-Scarred Demon: Flying. When this creature enters, search your library for a card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNE_SCARRED_DEMON,
        "Rune-Scarred Demon",
        "{5}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_enters(Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand)).with_text("When this creature enters, search your library for a card, put it into your hand, then shuffle."))
}
