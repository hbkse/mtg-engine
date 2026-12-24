use crate::ids::ASSAULT_GRIFFIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Assault Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSAULT_GRIFFIN,
        "Assault Griffin",
        "{3}{W}",
        &["Griffin"],
        3,
        2,
    )
    .with_keywords(&[Flying])
}
