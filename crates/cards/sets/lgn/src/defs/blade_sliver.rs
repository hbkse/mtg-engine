use crate::helpers::*;
use crate::ids::BLADE_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Blade Sliver: All Sliver creatures get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLADE_SLIVER, "Blade Sliver", "{2}{R}", &["Sliver"], 2, 2)
        .with_ability(Ability::anthem(creatures_of_type("Sliver"), 1, 0))
}
