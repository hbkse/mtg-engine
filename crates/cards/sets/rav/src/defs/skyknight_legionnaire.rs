use crate::ids::SKYKNIGHT_LEGIONNAIRE;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::card::CardDefinition;

// Skyknight Legionnaire: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYKNIGHT_LEGIONNAIRE,
        "Skyknight Legionnaire",
        "{1}{R}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Flying, Haste])
}
