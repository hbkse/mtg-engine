use crate::ids::WU_ELITE_CAVALRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wu Elite Cavalry: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WU_ELITE_CAVALRY,
        "Wu Elite Cavalry",
        "{3}{U}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
