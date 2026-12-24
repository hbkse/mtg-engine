use crate::ids::SWORN_GUARDIAN;
use mtg_engine_core::card::CardDefinition;

// Sworn Guardian:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWORN_GUARDIAN,
        "Sworn Guardian",
        "{1}{U}",
        &["Merfolk", "Warrior"],
        1,
        3,
    )
}
