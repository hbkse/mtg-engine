use crate::ids::PROWLING_CARACAL;
use mtg_engine_core::card::CardDefinition;

// Prowling Caracal: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLING_CARACAL,
        "Prowling Caracal",
        "{1}{W}",
        &["Cat"],
        3,
        1,
    )
}
