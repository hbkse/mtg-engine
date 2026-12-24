use crate::ids::SKYSHROUD_RIDGEBACK;
use mtg_engine_core::card::CardDefinition;

// Skyshroud Ridgeback: Fading 2 (This creature enters with two fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_RIDGEBACK,
        "Skyshroud Ridgeback",
        "{G}",
        &["Beast"],
        2,
        3,
    )
    .fading(2)
}
