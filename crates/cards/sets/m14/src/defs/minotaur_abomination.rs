use crate::ids::MINOTAUR_ABOMINATION;
use mtg_engine_core::card::CardDefinition;

// Minotaur Abomination: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_ABOMINATION,
        "Minotaur Abomination",
        "{4}{B}{B}",
        &["Zombie", "Minotaur"],
        4,
        6,
    )
}
