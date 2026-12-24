use crate::ids::GURMAG_ANGLER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Gurmag Angler: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GURMAG_ANGLER,
        "Gurmag Angler",
        "{6}{B}",
        &["Zombie", "Fish"],
        5,
        5,
    )
    .with_keywords(&[Delve])
}
