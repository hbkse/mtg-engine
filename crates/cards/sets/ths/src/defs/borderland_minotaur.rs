use crate::ids::BORDERLAND_MINOTAUR;
use mtg_engine_core::card::CardDefinition;

// Borderland Minotaur: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORDERLAND_MINOTAUR,
        "Borderland Minotaur",
        "{2}{R}{R}",
        &["Minotaur", "Warrior"],
        4,
        3,
    )
}
