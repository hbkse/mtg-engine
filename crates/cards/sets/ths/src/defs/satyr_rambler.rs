use crate::ids::SATYR_RAMBLER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Satyr Rambler: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(SATYR_RAMBLER, "Satyr Rambler", "{1}{R}", &["Satyr"], 2, 1)
        .with_keywords(&[Keyword::Trample])
}
