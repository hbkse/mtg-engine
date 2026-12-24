use crate::ids::HEARTHFIRE_HOBGOBLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hearthfire Hobgoblin: Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTHFIRE_HOBGOBLIN,
        "Hearthfire Hobgoblin",
        "{R/W}{R/W}{R/W}",
        &["Goblin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
