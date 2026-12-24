use crate::ids::GOBLIN_ROUGHRIDER;
use mtg_engine_core::card::CardDefinition;

// Goblin Roughrider: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ROUGHRIDER,
        "Goblin Roughrider",
        "{2}{R}",
        &["Goblin", "Knight"],
        3,
        2,
    )
}
