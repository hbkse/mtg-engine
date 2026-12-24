use crate::helpers::*;
use crate::ids::VETERAN_SWORDSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Veteran Swordsmith: Other Soldier creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_SWORDSMITH,
        "Veteran Swordsmith",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Soldier").other(),
        1,
        0,
    ))
}
