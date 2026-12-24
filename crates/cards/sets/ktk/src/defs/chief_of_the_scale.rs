use crate::helpers::*;
use crate::ids::CHIEF_OF_THE_SCALE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Chief of the Scale: Other Warrior creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_OF_THE_SCALE,
        "Chief of the Scale",
        "{W}{B}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Warrior").other(),
        0,
        1,
    ))
}
