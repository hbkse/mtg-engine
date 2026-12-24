use crate::ids::GOBLIN_PIKER;
use mtg_engine_core::card::CardDefinition;

// Goblin Piker: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_PIKER,
        "Goblin Piker",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
}
