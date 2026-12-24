use crate::helpers::*;
use crate::ids::ALWAYS_WATCHING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Always Watching: Nontoken creatures you control get +1/+1 and have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALWAYS_WATCHING, "Always Watching", "{1}{W}{W}")
        .with_ability(Ability::anthem(creatures_you_control().token(false), 1, 1))
        .with_ability(Ability::grant(
            creatures_you_control().token(false),
            Keyword::Vigilance,
        ))
}
