use crate::ids::VIASHINO_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Viashino Warrior: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_WARRIOR,
        "Viashino Warrior",
        "{3}{R}",
        &["Lizard", "Warrior"],
        4,
        2,
    )
}
