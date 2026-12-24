use crate::ids::ABBEY_GRIFFIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Abbey Griffin: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABBEY_GRIFFIN, "Abbey Griffin", "{3}{W}", &["Griffin"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
