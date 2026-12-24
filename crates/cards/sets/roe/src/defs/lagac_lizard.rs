use crate::ids::LAGAC_LIZARD;
use mtg_engine_core::card::*;

// Lagac Lizard
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAGAC_LIZARD, "Lagac Lizard", "{3}{R}", &["Lizard"], 3, 3)
}
