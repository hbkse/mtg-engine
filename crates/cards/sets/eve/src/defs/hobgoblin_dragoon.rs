use crate::ids::HOBGOBLIN_DRAGOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hobgoblin Dragoon: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOBGOBLIN_DRAGOON,
        "Hobgoblin Dragoon",
        "{2}{R/W}",
        &["Goblin", "Knight"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
