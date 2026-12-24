use crate::ids::MOANING_SPIRIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moaning Spirit: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOANING_SPIRIT,
        "Moaning Spirit",
        "{2}{B}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
