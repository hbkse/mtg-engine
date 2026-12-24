use crate::ids::CHARDALYN_DRAGON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Chardalyn Dragon: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARDALYN_DRAGON,
        "Chardalyn Dragon",
        "{6}",
        &["Dragon"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
