use crate::ids::ROTTED_HULK;
use mtg_engine_core::card::CardDefinition;

// Rotted Hulk:
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROTTED_HULK, "Rotted Hulk", "{3}{B}", &["Elemental"], 2, 5)
}
