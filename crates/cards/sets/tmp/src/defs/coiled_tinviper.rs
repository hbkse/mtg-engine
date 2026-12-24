use crate::ids::COILED_TINVIPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Coiled Tinviper: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(COILED_TINVIPER, "Coiled Tinviper", "{3}", &["Snake"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::FirstStrike])
}
