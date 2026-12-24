use crate::ids::BIRD_MAIDEN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Bird Maiden: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIRD_MAIDEN,
        "Bird Maiden",
        "{2}{R}",
        &["Human", "Bird"],
        1,
        2,
    )
    .with_keywords(&[Flying])
}
