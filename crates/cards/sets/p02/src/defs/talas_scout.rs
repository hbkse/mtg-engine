use crate::ids::TALAS_SCOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Talas Scout: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_SCOUT,
        "Talas Scout",
        "{1}{U}",
        &["Human", "Pirate", "Scout"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
