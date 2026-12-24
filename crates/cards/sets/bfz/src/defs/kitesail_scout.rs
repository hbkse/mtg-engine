use crate::ids::KITESAIL_SCOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kitesail Scout: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITESAIL_SCOUT,
        "Kitesail Scout",
        "{W}",
        &["Kor", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
