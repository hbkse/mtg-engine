use crate::ids::GOBLIN_CHARIOT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Goblin Chariot: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CHARIOT,
        "Goblin Chariot",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Haste])
}
