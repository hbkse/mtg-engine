use crate::helpers::*;
use crate::ids::POWER_BOOST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Power Boost: Creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POWER_BOOST, "Power Boost", "{2}{R}").with_ability(Ability::anthem(
        creatures_you_control(),
        1,
        0,
    ))
}
