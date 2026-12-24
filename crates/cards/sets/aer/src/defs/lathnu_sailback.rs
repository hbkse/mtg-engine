use crate::ids::LATHNU_SAILBACK;
use mtg_engine_core::card::CardDefinition;

// Lathnu Sailback:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATHNU_SAILBACK,
        "Lathnu Sailback",
        "{4}{R}",
        &["Lizard"],
        5,
        4,
    )
}
