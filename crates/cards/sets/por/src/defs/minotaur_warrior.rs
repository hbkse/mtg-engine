use crate::ids::MINOTAUR_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Minotaur Warrior: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_WARRIOR,
        "Minotaur Warrior",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
}
