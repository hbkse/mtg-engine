use crate::ids::MAKINDI_AERONAUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Makindi Aeronaut: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKINDI_AERONAUT,
        "Makindi Aeronaut",
        "{1}{W}",
        &["Kor", "Scout", "Ally"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
