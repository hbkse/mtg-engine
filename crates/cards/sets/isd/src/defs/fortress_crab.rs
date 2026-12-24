use crate::ids::FORTRESS_CRAB;
use mtg_engine_core::card::CardDefinition;

// Fortress Crab: vanilla 1/6.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORTRESS_CRAB, "Fortress Crab", "{3}{U}", &["Crab"], 1, 6)
}
