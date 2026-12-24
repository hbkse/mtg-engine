use crate::ids::ARMORED_CANCRIX;
use mtg_engine_core::card::CardDefinition;

// Armored Cancrix: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_CANCRIX,
        "Armored Cancrix",
        "{4}{U}",
        &["Crab"],
        2,
        5,
    )
}
