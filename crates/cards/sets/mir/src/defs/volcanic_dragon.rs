use crate::ids::VOLCANIC_DRAGON;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Volcanic Dragon: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLCANIC_DRAGON,
        "Volcanic Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Haste])
}
