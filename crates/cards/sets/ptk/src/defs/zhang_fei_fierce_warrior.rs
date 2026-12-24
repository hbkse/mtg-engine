use crate::ids::ZHANG_FEI_FIERCE_WARRIOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zhang Fei, Fierce Warrior: Vigilance; horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHANG_FEI_FIERCE_WARRIOR,
        "Zhang Fei, Fierce Warrior",
        "{4}{W}{W}",
        &["Human", "Soldier", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Horsemanship])
}
