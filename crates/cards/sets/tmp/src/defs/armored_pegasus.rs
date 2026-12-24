use crate::ids::ARMORED_PEGASUS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Armored Pegasus: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_PEGASUS,
        "Armored Pegasus",
        "{1}{W}",
        &["Pegasus"],
        1,
        2,
    )
    .with_keywords(&[Flying])
}
