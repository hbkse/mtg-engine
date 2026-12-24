use crate::helpers::*;
use crate::ids::BUILDERS_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Builder's Blessing: Untapped creatures you control get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BUILDERS_BLESSING, "Builder's Blessing", "{3}{W}")
        .with_ability(Ability::anthem(creatures_you_control().tapped(false), 0, 2))
}
