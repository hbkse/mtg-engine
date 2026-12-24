use crate::ids::LU_MENG_WU_GENERAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lu Meng, Wu General: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LU_MENG_WU_GENERAL,
        "Lu Meng, Wu General",
        "{3}{U}{U}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
}
