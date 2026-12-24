use crate::ids::BARBARIAN_GENERAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Barbarian General: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARIAN_GENERAL,
        "Barbarian General",
        "{4}{R}",
        &["Human", "Barbarian", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
