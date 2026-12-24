use crate::ids::PARDIC_WANDERER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Pardic Wanderer: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARDIC_WANDERER, "Pardic Wanderer", "{6}", &["Golem"], 5, 5)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
}
