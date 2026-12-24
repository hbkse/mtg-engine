use crate::ids::PRIZEFIGHTER_CONSTRUCT;
use mtg_engine_core::card::*;

// Prizefighter Construct:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIZEFIGHTER_CONSTRUCT,
        "Prizefighter Construct",
        "{5}",
        &["Construct"],
        6,
        2,
    )
    .also_type(CardType::Artifact)
}
