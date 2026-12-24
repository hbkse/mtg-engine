use crate::ids::RIPSCALE_PREDATOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Ripscale Predator: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPSCALE_PREDATOR,
        "Ripscale Predator",
        "{4}{R}{R}",
        &["Dinosaur"],
        6,
        5,
    )
    .with_keywords(&[Menace])
}
