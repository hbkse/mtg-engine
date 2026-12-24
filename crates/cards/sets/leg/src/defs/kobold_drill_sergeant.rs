use crate::ids::KOBOLD_DRILL_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kobold Drill Sergeant: Other Kobold creatures you control get +0/+1 and have trample.
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::creature()
            .subtype("Kobold")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        KOBOLD_DRILL_SERGEANT,
        "Kobold Drill Sergeant",
        "{1}{R}",
        &["Kobold", "Soldier"],
        1,
        2,
    )
    .with_ability(Ability::anthem(others(), 0, 1))
    .with_ability(Ability::grant(others(), Keyword::Trample))
}
