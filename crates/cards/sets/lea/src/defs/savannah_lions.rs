use crate::ids::SAVANNAH_LIONS;
use mtg_engine_core::card::CardDefinition;

// Savannah Lions: vanilla 2/1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAVANNAH_LIONS, "Savannah Lions", "{W}", &["Cat"], 2, 1)
}
