use crate::ids::SQUIRE;
use mtg_engine_core::card::CardDefinition;

// Squire:
pub fn card() -> CardDefinition {
    CardDefinition::creature(SQUIRE, "Squire", "{1}{W}", &["Human", "Soldier"], 1, 2)
}
