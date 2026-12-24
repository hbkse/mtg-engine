use crate::ids::ROYAL_FALCON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Royal Falcon: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROYAL_FALCON, "Royal Falcon", "{1}{W}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
}
