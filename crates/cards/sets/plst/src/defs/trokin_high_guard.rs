use crate::ids::TROKIN_HIGH_GUARD;
use mtg_engine_core::card::CardDefinition;

// Trokin High Guard: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROKIN_HIGH_GUARD,
        "Trokin High Guard",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
}
