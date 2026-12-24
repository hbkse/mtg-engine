use crate::ids::SHRIKE_FORCE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Shrike Force: Flying, double strike, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIKE_FORCE,
        "Shrike Force",
        "{2}{W}",
        &["Bird", "Knight"],
        1,
        3,
    )
    .with_keywords(&[Flying, DoubleStrike, Vigilance])
}
