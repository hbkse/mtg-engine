use crate::ids::SQUIRMING_MASS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Squirming Mass: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUIRMING_MASS,
        "Squirming Mass",
        "{1}{B}",
        &["Horror"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Fear])
}
