use crate::ids::SUNSPIRE_GRIFFIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sunspire Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSPIRE_GRIFFIN,
        "Sunspire Griffin",
        "{1}{W}{W}",
        &["Griffin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
