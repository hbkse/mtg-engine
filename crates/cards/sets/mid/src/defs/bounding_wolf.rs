use crate::ids::BOUNDING_WOLF;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bounding Wolf: Flash
// Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOUNDING_WOLF, "Bounding Wolf", "{2}{G}", &["Wolf"], 3, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Reach])
}
