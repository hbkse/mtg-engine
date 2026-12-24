use crate::ids::WEI_SCOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wei Scout: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEI_SCOUT,
        "Wei Scout",
        "{1}{B}",
        &["Human", "Soldier", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
