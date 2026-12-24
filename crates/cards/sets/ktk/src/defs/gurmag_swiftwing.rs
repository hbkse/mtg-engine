use crate::ids::GURMAG_SWIFTWING;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Gurmag Swiftwing: Flying, first strike, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GURMAG_SWIFTWING,
        "Gurmag Swiftwing",
        "{1}{B}",
        &["Bat"],
        1,
        2,
    )
    .with_keywords(&[Flying, FirstStrike, Haste])
}
