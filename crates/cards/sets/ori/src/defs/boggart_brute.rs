use crate::ids::BOGGART_BRUTE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Boggart Brute: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_BRUTE,
        "Boggart Brute",
        "{2}{R}",
        &["Goblin", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Menace])
}
