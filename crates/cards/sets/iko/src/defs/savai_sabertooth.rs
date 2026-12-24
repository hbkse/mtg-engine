use crate::ids::SAVAI_SABERTOOTH;
use mtg_engine_core::card::*;

// Savai Sabertooth:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAI_SABERTOOTH,
        "Savai Sabertooth",
        "{1}{W}",
        &["Cat"],
        3,
        1,
    )
}
