use crate::ids::AZURE_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Azure Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(AZURE_DRAKE, "Azure Drake", "{3}{U}", &["Drake"], 2, 4)
        .with_keywords(&[Keyword::Flying])
}
