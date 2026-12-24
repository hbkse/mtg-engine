use crate::ids::HURLOON_MINOTAUR;
use mtg_engine_core::card::CardDefinition;

// Hurloon Minotaur: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HURLOON_MINOTAUR,
        "Hurloon Minotaur",
        "{1}{R}{R}",
        &["Minotaur"],
        2,
        3,
    )
}
