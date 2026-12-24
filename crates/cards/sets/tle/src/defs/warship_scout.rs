use crate::ids::WARSHIP_SCOUT;
use mtg_engine_core::card::CardDefinition;

// Warship Scout: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARSHIP_SCOUT,
        "Warship Scout",
        "{R}",
        &["Human", "Scout"],
        2,
        1,
    )
}
