use crate::helpers::*;
use crate::ids::RISING_OF_THE_DAY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};

// Rising of the Day: Creatures you control have haste.
// Legendary creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RISING_OF_THE_DAY, "Rising of the Day", "{2}{R}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
        .with_ability(Ability::anthem(
            creatures_you_control().supertype(Supertype::Legendary),
            1,
            0,
        ))
}
