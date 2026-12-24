use crate::ids::SHATTERSKULL_RECRUIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Shatterskull Recruit: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERSKULL_RECRUIT,
        "Shatterskull Recruit",
        "{3}{R}{R}",
        &["Giant", "Warrior", "Ally"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace])
}
