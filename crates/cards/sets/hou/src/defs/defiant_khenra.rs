use crate::ids::DEFIANT_KHENRA;
use mtg_engine_core::card::*;

// Defiant Khenra:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFIANT_KHENRA,
        "Defiant Khenra",
        "{1}{R}",
        &["Jackal", "Warrior"],
        2,
        2,
    )
}
