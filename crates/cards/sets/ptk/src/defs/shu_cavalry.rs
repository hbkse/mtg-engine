use crate::ids::SHU_CAVALRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Shu Cavalry: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_CAVALRY,
        "Shu Cavalry",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
