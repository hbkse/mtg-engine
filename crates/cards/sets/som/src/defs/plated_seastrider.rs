use crate::ids::PLATED_SEASTRIDER;
use mtg_engine_core::card::CardDefinition;

// Plated Seastrider:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATED_SEASTRIDER,
        "Plated Seastrider",
        "{U}{U}",
        &["Beast"],
        1,
        4,
    )
}
