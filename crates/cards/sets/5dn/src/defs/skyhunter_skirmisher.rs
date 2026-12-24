use crate::ids::SKYHUNTER_SKIRMISHER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Skyhunter Skirmisher: Flying, double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYHUNTER_SKIRMISHER,
        "Skyhunter Skirmisher",
        "{1}{W}{W}",
        &["Cat", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Flying, DoubleStrike])
}
