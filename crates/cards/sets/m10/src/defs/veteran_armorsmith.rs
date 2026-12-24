use crate::helpers::*;
use crate::ids::VETERAN_ARMORSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Veteran Armorsmith: Other Soldier creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_ARMORSMITH,
        "Veteran Armorsmith",
        "{W}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Soldier").other(),
        0,
        1,
    ))
}
