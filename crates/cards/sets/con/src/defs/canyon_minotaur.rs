use crate::ids::CANYON_MINOTAUR;
use mtg_engine_core::card::CardDefinition;

// Canyon Minotaur: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANYON_MINOTAUR,
        "Canyon Minotaur",
        "{3}{R}",
        &["Minotaur", "Warrior"],
        3,
        3,
    )
}
