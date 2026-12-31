use crate::helpers::*;
use crate::ids::KIRK_MAN_OF_ACTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kirk, Man of Action: Other Officers, Artificers, Doctors, Pilots, Scientists, and Spacecraft creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIRK_MAN_OF_ACTION,
        "Kirk, Man of Action",
        "{2}{G}{W}{U}",
        &["Human", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .other()
            .subtype("Officer")
            .subtype("Artificer")
            .subtype("Doctor")
            .subtype("Pilot")
            .subtype("Scientist")
            .subtype("Spacecraft"),
        2,
        2,
    ))
}
