use crate::ids::SHU_ELITE_COMPANIONS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Shu Elite Companions: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_ELITE_COMPANIONS,
        "Shu Elite Companions",
        "{4}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
