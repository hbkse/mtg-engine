use crate::helpers::*;
use crate::ids::COLLECTIVE_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Collective Blessing: Creatures you control get +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLLECTIVE_BLESSING, "Collective Blessing", "{3}{G}{G}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 3, 3))
}
