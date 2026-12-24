use crate::ids::EKUNDU_GRIFFIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Ekundu Griffin: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EKUNDU_GRIFFIN,
        "Ekundu Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying, FirstStrike])
}
