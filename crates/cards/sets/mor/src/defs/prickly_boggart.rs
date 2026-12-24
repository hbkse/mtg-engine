use crate::ids::PRICKLY_BOGGART;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Prickly Boggart: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRICKLY_BOGGART,
        "Prickly Boggart",
        "{B}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Fear])
}
