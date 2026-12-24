use crate::ids::GLUTTONOUS_ZOMBIE;
use mtg_engine_core::ability::Keyword::Fear;
use mtg_engine_core::card::CardDefinition;

// Gluttonous Zombie: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_ZOMBIE,
        "Gluttonous Zombie",
        "{4}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_keywords(&[Fear])
}
