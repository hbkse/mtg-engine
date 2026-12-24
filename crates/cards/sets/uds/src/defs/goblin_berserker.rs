use crate::ids::GOBLIN_BERSERKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Berserker: First strike, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BERSERKER,
        "Goblin Berserker",
        "{3}{R}",
        &["Goblin", "Berserker"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
}
