use crate::helpers::*;
use crate::ids::KARGAN_WARLEADER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kargan Warleader: Other Warriors you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARGAN_WARLEADER,
        "Kargan Warleader",
        "{1}{R}{W}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Warrior")
            .other(),
        1,
        1,
    ))
}
