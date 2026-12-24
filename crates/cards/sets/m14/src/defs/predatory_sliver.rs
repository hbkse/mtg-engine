use crate::helpers::*;
use crate::ids::PREDATORY_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Predatory Sliver: Sliver creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREDATORY_SLIVER,
        "Predatory Sliver",
        "{1}{G}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Sliver"),
        1,
        1,
    ))
}
