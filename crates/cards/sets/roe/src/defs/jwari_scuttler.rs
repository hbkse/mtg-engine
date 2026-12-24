use crate::ids::JWARI_SCUTTLER;
use mtg_engine_core::card::*;

// Jwari Scuttler
pub fn card() -> CardDefinition {
    CardDefinition::creature(JWARI_SCUTTLER, "Jwari Scuttler", "{2}{U}", &["Crab"], 2, 3)
}
