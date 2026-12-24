use crate::ids::SHU_GENERAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Shu General: Vigilance; horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_GENERAL,
        "Shu General",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Horsemanship])
}
