use crate::helpers::*;
use crate::ids::DICTATE_OF_HELIOD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Dictate of Heliod: Flash
// Creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DICTATE_OF_HELIOD, "Dictate of Heliod", "{3}{W}{W}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(creatures_you_control(), 2, 2))
}
