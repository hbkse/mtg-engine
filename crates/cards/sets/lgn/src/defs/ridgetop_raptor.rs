use crate::ids::RIDGETOP_RAPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ridgetop Raptor: Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDGETOP_RAPTOR,
        "Ridgetop Raptor",
        "{3}{R}",
        &["Dinosaur", "Beast"],
        2,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
