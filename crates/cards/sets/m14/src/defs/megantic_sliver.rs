use crate::helpers::*;
use crate::ids::MEGANTIC_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Megantic Sliver: Sliver creatures you control get +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEGANTIC_SLIVER,
        "Megantic Sliver",
        "{5}{G}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Sliver"),
        3,
        3,
    ))
}
