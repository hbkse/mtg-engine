use crate::ids::KALONIAN_BEHEMOTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kalonian Behemoth: Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALONIAN_BEHEMOTH,
        "Kalonian Behemoth",
        "{5}{G}{G}",
        &["Beast"],
        9,
        9,
    )
    .with_keywords(&[Keyword::Shroud])
}
