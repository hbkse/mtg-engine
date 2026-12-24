use crate::ids::RAGING_REDCAP;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Raging Redcap: Double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_REDCAP,
        "Raging Redcap",
        "{2}{R}",
        &["Goblin", "Knight"],
        1,
        2,
    )
    .with_keywords(&[DoubleStrike])
}
