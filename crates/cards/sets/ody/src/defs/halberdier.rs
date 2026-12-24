use crate::ids::HALBERDIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Halberdier: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALBERDIER,
        "Halberdier",
        "{3}{R}",
        &["Human", "Barbarian"],
        3,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
