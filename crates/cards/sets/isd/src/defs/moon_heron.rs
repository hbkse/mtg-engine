use crate::ids::MOON_HERON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moon Heron: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOON_HERON,
        "Moon Heron",
        "{3}{U}",
        &["Spirit", "Bird"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
