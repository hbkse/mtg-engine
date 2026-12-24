use crate::helpers::*;
use crate::ids::KOBOLD_TASKMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Kobold Taskmaster: Other Kobold creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOBOLD_TASKMASTER,
        "Kobold Taskmaster",
        "{1}{R}",
        &["Kobold"],
        1,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Kobold").other(),
        1,
        0,
    ))
}
