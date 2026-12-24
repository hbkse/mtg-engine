use crate::helpers::*;
use crate::ids::CHIEF_OF_THE_EDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Chief of the Edge: Other Warrior creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_OF_THE_EDGE,
        "Chief of the Edge",
        "{W}{B}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Warrior").other(),
        1,
        0,
    ))
}
