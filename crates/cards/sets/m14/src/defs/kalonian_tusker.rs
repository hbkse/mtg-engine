use crate::ids::KALONIAN_TUSKER;
use mtg_engine_core::card::CardDefinition;

// Kalonian Tusker: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALONIAN_TUSKER,
        "Kalonian Tusker",
        "{G}{G}",
        &["Beast"],
        3,
        3,
    )
}
