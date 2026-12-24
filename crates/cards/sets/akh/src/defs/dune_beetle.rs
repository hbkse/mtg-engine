use crate::ids::DUNE_BEETLE;
use mtg_engine_core::card::*;

// Dune Beetle:
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUNE_BEETLE, "Dune Beetle", "{1}{B}", &["Insect"], 1, 4)
}
