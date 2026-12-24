use crate::ids::VASTWOOD_GORGER;
use mtg_engine_core::card::CardDefinition;

// Vastwood Gorger: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VASTWOOD_GORGER,
        "Vastwood Gorger",
        "{5}{G}",
        &["Wurm"],
        5,
        6,
    )
}
