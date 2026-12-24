use crate::helpers::*;
use crate::ids::ULTRAMARINES_HONOUR_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ultramarines Honour Guard: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Other creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRAMARINES_HONOUR_GUARD,
        "Ultramarines Honour Guard",
        "{3}{W}",
        &["Astartes", "Warrior"],
        2,
        2,
    )
    .squad("{2}")
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
}
