use crate::ids::SLIVER_CONSTRUCT;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};

// Sliver Construct: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIVER_CONSTRUCT,
        "Sliver Construct",
        "{3}",
        &["Sliver", "Construct"],
        2,
        2,
    )
    .also_type(Artifact)
}
