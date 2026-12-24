use crate::helpers::*;
use crate::ids::FLOWSTONE_SURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Flowstone Surge: Creatures you control get +1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLOWSTONE_SURGE, "Flowstone Surge", "{1}{R}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, -1))
}
