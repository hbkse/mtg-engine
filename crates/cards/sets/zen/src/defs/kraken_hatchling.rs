use crate::ids::KRAKEN_HATCHLING;
use mtg_engine_core::card::CardDefinition;

// Kraken Hatchling: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAKEN_HATCHLING,
        "Kraken Hatchling",
        "{U}",
        &["Kraken"],
        0,
        4,
    )
}
