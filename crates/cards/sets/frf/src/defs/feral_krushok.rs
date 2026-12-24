use crate::ids::FERAL_KRUSHOK;
use mtg_engine_core::card::*;

// Feral Krushok:
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERAL_KRUSHOK, "Feral Krushok", "{4}{G}", &["Beast"], 5, 4)
}
