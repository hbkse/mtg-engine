use crate::helpers::*;
use crate::ids::CLOUDSPIRE_CAPTAIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cloudspire Captain: Mounts and Vehicles you control get +1/+1.
// This creature saddles Mounts and crews Vehicles as though its power were 2 greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDSPIRE_CAPTAIN,
        "Cloudspire Captain",
        "{2}{W}",
        &["Human", "Pilot"],
        2,
        3,
    )
    .with_ability(Ability::anthem(mount_or_vehicle().you_control(), 1, 1))
    .with_ability(Ability::Static(
        StaticAbility::crews_and_saddles_as_though_power_greater(ObjectFilter::attached_self(), 2),
    ))
}
