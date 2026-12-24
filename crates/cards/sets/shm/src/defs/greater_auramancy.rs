use crate::helpers::*;
use crate::ids::GREATER_AURAMANCY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Greater Auramancy: Other enchantments you control have shroud. (A permanent with shroud can't be the target of spells or abilities.)
// Enchanted creatures you control have shroud.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GREATER_AURAMANCY, "Greater Auramancy", "{1}{W}")
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control()
                .other(),
            Keyword::Shroud,
        ))
        .with_ability(Ability::grant(
            creatures_you_control().enchanted(true),
            Keyword::Shroud,
        ))
}
