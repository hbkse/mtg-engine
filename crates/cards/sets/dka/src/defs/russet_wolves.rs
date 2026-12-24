use crate::ids::RUSSET_WOLVES;
use mtg_engine_core::card::CardDefinition;

// Russet Wolves:
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSSET_WOLVES, "Russet Wolves", "{3}{R}", &["Wolf"], 3, 3)
}
