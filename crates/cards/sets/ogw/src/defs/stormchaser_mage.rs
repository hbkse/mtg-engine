use crate::ids::STORMCHASER_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Stormchaser Mage: Flying, haste
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCHASER_MAGE,
        "Stormchaser Mage",
        "{U}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::prowess())
}
