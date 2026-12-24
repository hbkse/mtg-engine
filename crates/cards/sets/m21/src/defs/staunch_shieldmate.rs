use crate::ids::STAUNCH_SHIELDMATE;
use mtg_engine_core::card::CardDefinition;

// Staunch Shieldmate: vanilla 1/3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAUNCH_SHIELDMATE,
        "Staunch Shieldmate",
        "{W}",
        &["Dwarf", "Soldier"],
        1,
        3,
    )
}
