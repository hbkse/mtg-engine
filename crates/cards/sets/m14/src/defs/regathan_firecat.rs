use crate::ids::REGATHAN_FIRECAT;
use mtg_engine_core::card::CardDefinition;

// Regathan Firecat: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGATHAN_FIRECAT,
        "Regathan Firecat",
        "{2}{R}",
        &["Elemental", "Cat"],
        4,
        1,
    )
}
