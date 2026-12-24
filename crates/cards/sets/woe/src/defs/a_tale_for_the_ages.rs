use crate::helpers::*;
use crate::ids::A_TALE_FOR_THE_AGES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// A Tale for the Ages: Enchanted creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(A_TALE_FOR_THE_AGES, "A Tale for the Ages", "{1}{W}").with_ability(
        Ability::anthem(creatures_you_control().enchanted(true), 2, 2),
    )
}
