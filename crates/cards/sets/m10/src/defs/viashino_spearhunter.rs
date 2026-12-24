use crate::ids::VIASHINO_SPEARHUNTER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Viashino Spearhunter: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_SPEARHUNTER,
        "Viashino Spearhunter",
        "{2}{R}",
        &["Lizard", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
}
