use crate::ids::DEVOURING_DEEP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Devouring Deep: Islandwalk
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEVOURING_DEEP, "Devouring Deep", "{2}{U}", &["Fish"], 1, 2)
        .with_keywords(&[Keyword::Islandwalk])
}
