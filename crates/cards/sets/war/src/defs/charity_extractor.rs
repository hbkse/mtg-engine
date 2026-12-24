use crate::ids::CHARITY_EXTRACTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Charity Extractor: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARITY_EXTRACTOR,
        "Charity Extractor",
        "{3}{B}",
        &["Human", "Knight"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Lifelink])
}
