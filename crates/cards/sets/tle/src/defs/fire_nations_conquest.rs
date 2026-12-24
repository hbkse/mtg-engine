use crate::helpers::*;
use crate::ids::FIRE_NATIONS_CONQUEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Fire Nation's Conquest: Creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIRE_NATIONS_CONQUEST, "Fire Nation's Conquest", "{2}{R}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 0))
}
