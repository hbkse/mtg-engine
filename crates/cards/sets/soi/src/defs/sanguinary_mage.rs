use crate::ids::SANGUINARY_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sanguinary Mage: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINARY_MAGE,
        "Sanguinary Mage",
        "{1}{R}",
        &["Vampire", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::prowess())
}
