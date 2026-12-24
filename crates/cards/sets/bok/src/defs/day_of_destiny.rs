use crate::helpers::*;
use crate::ids::DAY_OF_DESTINY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;

// Day of Destiny: Legendary creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAY_OF_DESTINY, "Day of Destiny", "{3}{W}")
        .legendary()
        .with_ability(Ability::anthem(
            creatures_you_control().supertype(Supertype::Legendary),
            2,
            2,
        ))
}
