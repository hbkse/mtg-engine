use crate::ids::CLOUD_MANTA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cloud Manta: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOUD_MANTA, "Cloud Manta", "{3}{U}", &["Fish"], 3, 2)
        .with_keywords(&[Keyword::Flying])
}
