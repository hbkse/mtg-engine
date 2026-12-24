use crate::ids::LAZOTEP_BEHEMOTH;
use mtg_engine_core::card::*;

// Lazotep Behemoth:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZOTEP_BEHEMOTH,
        "Lazotep Behemoth",
        "{4}{B}",
        &["Zombie", "Hippo"],
        5,
        4,
    )
}
