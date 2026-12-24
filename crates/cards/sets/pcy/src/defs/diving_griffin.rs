use crate::ids::DIVING_GRIFFIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Diving Griffin: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVING_GRIFFIN,
        "Diving Griffin",
        "{1}{W}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying, Vigilance])
}
