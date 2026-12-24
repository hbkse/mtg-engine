use crate::ids::TRAVELING_PHILOSOPHER;
use mtg_engine_core::card::CardDefinition;

// Traveling Philosopher: vanilla 2/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAVELING_PHILOSOPHER,
        "Traveling Philosopher",
        "{1}{W}",
        &["Human", "Advisor"],
        2,
        2,
    )
}
