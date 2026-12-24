use crate::ids::TOWERING_INDRIK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;

// Towering Indrik: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWERING_INDRIK,
        "Towering Indrik",
        "{3}{G}",
        &["Beast"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach])
}
