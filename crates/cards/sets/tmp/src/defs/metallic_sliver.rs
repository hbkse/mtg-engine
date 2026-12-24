use crate::ids::METALLIC_SLIVER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Metallic Sliver:
pub fn card() -> CardDefinition {
    CardDefinition::creature(METALLIC_SLIVER, "Metallic Sliver", "{1}", &["Sliver"], 1, 1)
        .also_type(CardType::Artifact)
}
