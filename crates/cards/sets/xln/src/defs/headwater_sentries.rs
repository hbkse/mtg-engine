use crate::ids::HEADWATER_SENTRIES;
use mtg_engine_core::card::*;

// Headwater Sentries:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADWATER_SENTRIES,
        "Headwater Sentries",
        "{3}{U}",
        &["Merfolk", "Warrior"],
        2,
        5,
    )
}
