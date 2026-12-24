use crate::ids::GOBLIN_DEATHRAIDERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Deathraiders: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_DEATHRAIDERS,
        "Goblin Deathraiders",
        "{B}{R}",
        &["Goblin", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Trample])
}
