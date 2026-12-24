use crate::ids::PRIZED_GRIFFIN;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Prized Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIZED_GRIFFIN,
        "Prized Griffin",
        "{4}{W}",
        &["Griffin"],
        3,
        4,
    )
    .with_keywords(&[Flying])
}
