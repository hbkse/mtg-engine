use crate::ids::QUEENS_BAY_SOLDIER;
use mtg_engine_core::card::*;

// Queen's Bay Soldier:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEENS_BAY_SOLDIER,
        "Queen's Bay Soldier",
        "{1}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
}
