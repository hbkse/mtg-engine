use crate::ids::WANING_WURM;
use mtg_engine_core::card::CardDefinition;

// Waning Wurm: Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANING_WURM,
        "Waning Wurm",
        "{3}{B}",
        &["Zombie", "Wurm"],
        7,
        6,
    )
    .vanishing(Some(2))
}
