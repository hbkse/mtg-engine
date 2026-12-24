use crate::ids::PANTHER_WARRIORS;
use mtg_engine_core::card::CardDefinition;

// Panther Warriors: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PANTHER_WARRIORS,
        "Panther Warriors",
        "{4}{G}",
        &["Cat", "Warrior"],
        6,
        3,
    )
}
