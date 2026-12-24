use crate::ids::SEVERED_LEGION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Severed Legion: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEVERED_LEGION,
        "Severed Legion",
        "{1}{B}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Fear])
}
