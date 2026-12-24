use crate::ids::WATCHWOLF;
use mtg_engine_core::card::*;

// Watchwolf:
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATCHWOLF, "Watchwolf", "{G}{W}", &["Wolf"], 3, 3)
}
