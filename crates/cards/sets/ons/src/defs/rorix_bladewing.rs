use crate::ids::RORIX_BLADEWING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Rorix Bladewing: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RORIX_BLADEWING,
        "Rorix Bladewing",
        "{3}{R}{R}{R}",
        &["Dragon"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
