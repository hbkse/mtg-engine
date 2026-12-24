use crate::ids::NEEDLEPEAK_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Needlepeak Spider: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEEDLEPEAK_SPIDER,
        "Needlepeak Spider",
        "{3}{R}",
        &["Spider"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Reach])
}
