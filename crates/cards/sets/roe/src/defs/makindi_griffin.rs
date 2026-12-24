use crate::ids::MAKINDI_GRIFFIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Makindi Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKINDI_GRIFFIN,
        "Makindi Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
