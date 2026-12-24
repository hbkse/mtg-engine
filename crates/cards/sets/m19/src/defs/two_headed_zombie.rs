use crate::ids::TWO_HEADED_ZOMBIE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Two-Headed Zombie: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_ZOMBIE,
        "Two-Headed Zombie",
        "{3}{B}",
        &["Zombie"],
        4,
        2,
    )
    .with_keywords(&[Menace])
}
