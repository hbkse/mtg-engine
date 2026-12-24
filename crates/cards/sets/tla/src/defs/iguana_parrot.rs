use crate::ids::IGUANA_PARROT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Iguana Parrot: Flying, vigilance
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGUANA_PARROT,
        "Iguana Parrot",
        "{2}{U}",
        &["Lizard", "Bird", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::prowess())
}
