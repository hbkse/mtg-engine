use crate::ids::SCROUNGER_OF_SOULS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Scrounger of Souls: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCROUNGER_OF_SOULS,
        "Scrounger of Souls",
        "{4}{B}",
        &["Horror"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
}
