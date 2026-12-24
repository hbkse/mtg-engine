use crate::ids::STORMFRONT_PEGASUS;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Stormfront Pegasus: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMFRONT_PEGASUS,
        "Stormfront Pegasus",
        "{1}{W}",
        &["Pegasus"],
        2,
        1,
    )
    .with_keywords(&[Flying])
}
