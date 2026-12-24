use crate::ids::KEEPERS_OF_THE_FAITH;
use mtg_engine_core::card::CardDefinition;

// Keepers of the Faith
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPERS_OF_THE_FAITH,
        "Keepers of the Faith",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
}
