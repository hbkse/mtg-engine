use crate::helpers::*;
use crate::ids::ANTHEM_OF_CHAMPIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Anthem of Champions: Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANTHEM_OF_CHAMPIONS, "Anthem of Champions", "{G}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
}
