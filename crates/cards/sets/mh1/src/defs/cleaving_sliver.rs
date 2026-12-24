use crate::helpers::*;
use crate::ids::CLEAVING_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Cleaving Sliver: Sliver creatures you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEAVING_SLIVER,
        "Cleaving Sliver",
        "{3}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Sliver"),
        2,
        0,
    ))
}
