use crate::ids::LU_BU_MASTER_AT_ARMS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lu Bu, Master-at-Arms: Haste; horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LU_BU_MASTER_AT_ARMS,
        "Lu Bu, Master-at-Arms",
        "{5}{R}",
        &["Human", "Soldier", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste, Keyword::Horsemanship])
}
