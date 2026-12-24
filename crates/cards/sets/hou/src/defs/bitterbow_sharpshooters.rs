use crate::ids::BITTERBOW_SHARPSHOOTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Bitterbow Sharpshooters: Reach, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BITTERBOW_SHARPSHOOTERS,
        "Bitterbow Sharpshooters",
        "{4}{G}",
        &["Jackal", "Archer"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
}
