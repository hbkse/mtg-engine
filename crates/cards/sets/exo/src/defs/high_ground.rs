use crate::helpers::*;
use crate::ids::HIGH_GROUND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// High Ground: Each creature you control can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIGH_GROUND, "High Ground", "{W}").with_ability(Ability::Static(
        // Rule 509.1b: a blocking permission.
        StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::block_additional(1),
        },
    ))
}
