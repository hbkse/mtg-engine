use crate::helpers::*;
use crate::ids::PLATED_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Plated Sliver: All Sliver creatures get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLATED_SLIVER, "Plated Sliver", "{W}", &["Sliver"], 1, 1)
        .with_ability(Ability::anthem(creatures_of_type("Sliver"), 0, 1))
}
