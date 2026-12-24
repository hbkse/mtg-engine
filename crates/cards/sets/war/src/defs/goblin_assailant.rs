use crate::ids::GOBLIN_ASSAILANT;
use mtg_engine_core::card::CardDefinition;

// Goblin Assailant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ASSAILANT,
        "Goblin Assailant",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
}
