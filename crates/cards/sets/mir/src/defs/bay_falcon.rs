use crate::ids::BAY_FALCON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bay Falcon: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(BAY_FALCON, "Bay Falcon", "{1}{U}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
