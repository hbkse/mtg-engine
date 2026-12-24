use crate::ids::TALAS_AIR_SHIP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Talas Air Ship: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_AIR_SHIP,
        "Talas Air Ship",
        "{3}{U}",
        &["Human", "Pirate"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
