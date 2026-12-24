use crate::ids::CONCORDIA_PEGASUS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Concordia Pegasus: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCORDIA_PEGASUS,
        "Concordia Pegasus",
        "{1}{W}",
        &["Pegasus"],
        1,
        3,
    )
    .with_keywords(&[Flying])
}
