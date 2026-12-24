use crate::ids::GOBLIN_STRIKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Striker: First strike, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_STRIKER,
        "Goblin Striker",
        "{1}{R}",
        &["Goblin", "Berserker"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
}
