use crate::ids::ANCIENT_CRAB;
use mtg_engine_core::card::*;

// Ancient Crab:
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_CRAB, "Ancient Crab", "{1}{U}{U}", &["Crab"], 1, 5)
}
