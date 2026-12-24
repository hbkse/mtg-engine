use crate::ids::ANABA_BODYGUARD;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Anaba Bodyguard: First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANABA_BODYGUARD,
        "Anaba Bodyguard",
        "{3}{R}",
        &["Minotaur"],
        2,
        3,
    )
    .with_keywords(&[FirstStrike])
}
