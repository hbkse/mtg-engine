use crate::helpers::*;
use crate::ids::WIZENED_CENN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wizened Cenn: Other Kithkin creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIZENED_CENN,
        "Wizened Cenn",
        "{W}{W}",
        &["Kithkin", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Kithkin").other(),
        1,
        1,
    ))
}
