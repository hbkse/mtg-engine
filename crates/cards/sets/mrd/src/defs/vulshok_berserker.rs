use crate::ids::VULSHOK_BERSERKER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Vulshok Berserker: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULSHOK_BERSERKER,
        "Vulshok Berserker",
        "{3}{R}",
        &["Human", "Berserker"],
        3,
        2,
    )
    .with_keywords(&[Haste])
}
