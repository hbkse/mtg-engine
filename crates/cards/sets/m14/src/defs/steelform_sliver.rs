use crate::helpers::*;
use crate::ids::STEELFORM_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Steelform Sliver: Sliver creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEELFORM_SLIVER,
        "Steelform Sliver",
        "{2}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Sliver"),
        0,
        1,
    ))
}
