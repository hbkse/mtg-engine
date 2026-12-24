use crate::ids::STONEWORK_PUMA;
use mtg_engine_core::card::*;

// Stonework Puma:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEWORK_PUMA,
        "Stonework Puma",
        "{3}",
        &["Cat", "Ally"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
}
