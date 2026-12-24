use crate::ids::SERAPH_OF_DAWN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Seraph of Dawn: Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPH_OF_DAWN,
        "Seraph of Dawn",
        "{2}{W}{W}",
        &["Angel"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
