use crate::ids::GOBLIN_TRAILBLAZER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Trailblazer: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TRAILBLAZER,
        "Goblin Trailblazer",
        "{1}{R}",
        &["Goblin", "Pirate"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Menace])
}
