use crate::helpers::*;
use crate::ids::RAGE_REFLECTION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Rage Reflection: Creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAGE_REFLECTION, "Rage Reflection", "{4}{R}{R}").with_ability(
        Ability::grant(creatures_you_control(), Keyword::DoubleStrike),
    )
}
