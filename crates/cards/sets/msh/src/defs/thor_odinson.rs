use crate::ids::THOR_ODINSON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Thor Odinson: Flying, vigilance, prowess, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn twice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOR_ODINSON,
        "Thor Odinson",
        "{3}{R}{W}",
        &["God", "Warrior", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    // Rule 702.108b: each instance of prowess triggers separately.
    .with_ability(Ability::prowess())
    .with_ability(Ability::prowess())
}
