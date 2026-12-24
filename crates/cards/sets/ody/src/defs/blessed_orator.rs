use crate::helpers::*;
use crate::ids::BLESSED_ORATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Blessed Orator: Other creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLESSED_ORATOR,
        "Blessed Orator",
        "{3}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(Ability::anthem(creatures_you_control().other(), 0, 1))
}
