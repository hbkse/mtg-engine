use crate::ids::VIASHINO_RUNNER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Viashino Runner: Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_RUNNER,
        "Viashino Runner",
        "{3}{R}",
        &["Lizard"],
        3,
        2,
    )
    .with_keywords(&[Menace])
}
