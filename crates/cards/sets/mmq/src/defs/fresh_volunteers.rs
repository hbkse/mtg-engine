use crate::ids::FRESH_VOLUNTEERS;
use mtg_engine_core::card::CardDefinition;

// Fresh Volunteers (no rules text).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRESH_VOLUNTEERS,
        "Fresh Volunteers",
        "{1}{W}",
        &["Human", "Rebel"],
        2,
        2,
    )
}
