use crate::helpers::*;
use crate::ids::ORCISH_ORIFLAMME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Orcish Oriflamme: Attacking creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ORCISH_ORIFLAMME, "Orcish Oriflamme", "{3}{R}")
        .with_ability(Ability::anthem(creatures_you_control().attacking(), 1, 0))
}
