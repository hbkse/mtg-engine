use crate::ids::RAMIREZ_DEPIETRO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ramirez DePietro: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMIREZ_DEPIETRO,
        "Ramirez DePietro",
        "{3}{U}{B}{B}",
        &["Human", "Pirate"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
}
