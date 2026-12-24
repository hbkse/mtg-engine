use crate::ids::PEREGRINE_GRIFFIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Peregrine Griffin: Flying
// First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEREGRINE_GRIFFIN,
        "Peregrine Griffin",
        "{4}{W}",
        &["Griffin"],
        2,
        4,
    )
    .with_keywords(&[Flying, FirstStrike])
}
