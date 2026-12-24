use crate::ids::LIZARD_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Lizard Warrior: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIZARD_WARRIOR,
        "Lizard Warrior",
        "{3}{R}",
        &["Lizard", "Warrior"],
        4,
        2,
    )
}
