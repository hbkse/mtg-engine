use crate::ids::FERAL_MAAKA;
use mtg_engine_core::card::CardDefinition;

// Feral Maaka:
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERAL_MAAKA, "Feral Maaka", "{1}{R}", &["Cat"], 2, 2)
}
