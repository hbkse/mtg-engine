use crate::helpers::*;
use crate::ids::GLORIOUS_ANTHEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Glorious Anthem: Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLORIOUS_ANTHEM, "Glorious Anthem", "{1}{W}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
}
