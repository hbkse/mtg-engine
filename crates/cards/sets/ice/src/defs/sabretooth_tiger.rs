use crate::ids::SABRETOOTH_TIGER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Sabretooth Tiger: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABRETOOTH_TIGER,
        "Sabretooth Tiger",
        "{2}{R}",
        &["Cat"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
}
