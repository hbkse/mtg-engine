use crate::ids::UNDEAD_MINOTAUR;
use mtg_engine_core::card::CardDefinition;

// Undead Minotaur: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_MINOTAUR,
        "Undead Minotaur",
        "{2}{B}",
        &["Zombie", "Minotaur"],
        2,
        3,
    )
}
