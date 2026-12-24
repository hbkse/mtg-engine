use crate::ids::GOLD_FORGED_SENTINEL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Gold-Forged Sentinel: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLD_FORGED_SENTINEL,
        "Gold-Forged Sentinel",
        "{6}",
        &["Chimera"],
        4,
        4,
    )
    .also_type(Artifact)
    .with_keywords(&[Flying])
}
