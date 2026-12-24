use crate::helpers::*;
use crate::ids::GOBLIN_ORIFLAMME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Goblin Oriflamme: Attacking creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_ORIFLAMME, "Goblin Oriflamme", "{1}{R}")
        .with_ability(Ability::anthem(creatures_you_control().attacking(), 1, 0))
}
