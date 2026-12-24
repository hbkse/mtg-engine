use crate::ids::FIREBENDING_STUDENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};

// Firebending Student: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Firebending X, where X is this creature's power. (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREBENDING_STUDENT,
        "Firebending Student",
        "{1}{R}",
        &["Human", "Monk"],
        1,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::firebending_x(Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    }))
}
