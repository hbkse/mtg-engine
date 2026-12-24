use crate::helpers::*;
use crate::ids::INTANGIBLE_VIRTUE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Intangible Virtue: Creature tokens you control get +1/+1 and have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INTANGIBLE_VIRTUE, "Intangible Virtue", "{1}{W}")
        .with_ability(Ability::anthem(creatures_you_control().token(true), 1, 1))
        .with_ability(Ability::grant(
            creatures_you_control().token(true),
            Keyword::Vigilance,
        ))
}
