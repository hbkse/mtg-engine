use crate::ids::FEARLESS_HALBERDIER;
use mtg_engine_core::card::CardDefinition;

// Fearless Halberdier: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEARLESS_HALBERDIER,
        "Fearless Halberdier",
        "{2}{R}",
        &["Human", "Warrior"],
        3,
        2,
    )
}
