use crate::ids::RUBBLEBACK_RHINO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;

// Rubbleback Rhino: Hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBACK_RHINO,
        "Rubbleback Rhino",
        "{4}{G}",
        &["Rhino"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Hexproof])
}
