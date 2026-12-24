use crate::ids::BENTHIC_GIANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Benthic Giant: Hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(BENTHIC_GIANT, "Benthic Giant", "{5}{U}", &["Giant"], 4, 5)
        .with_keywords(&[Keyword::Hexproof])
}
