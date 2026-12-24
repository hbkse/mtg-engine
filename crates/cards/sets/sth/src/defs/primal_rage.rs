use crate::helpers::*;
use crate::ids::PRIMAL_RAGE;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;

// Primal Rage: Creatures you control have trample. (A creature with trample can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMAL_RAGE, "Primal Rage", "{1}{G}")
        .with_ability(Ability::grant(creatures_you_control(), Trample))
}
