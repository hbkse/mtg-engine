use crate::helpers::*;
use crate::ids::GAEAS_ANTHEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Gaea's Anthem: Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GAEAS_ANTHEM, "Gaea's Anthem", "{1}{G}{G}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
}
