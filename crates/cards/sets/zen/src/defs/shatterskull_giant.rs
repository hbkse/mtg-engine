use crate::ids::SHATTERSKULL_GIANT;
use mtg_engine_core::card::*;

// Shatterskull Giant:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERSKULL_GIANT,
        "Shatterskull Giant",
        "{2}{R}{R}",
        &["Giant", "Warrior"],
        4,
        3,
    )
}
