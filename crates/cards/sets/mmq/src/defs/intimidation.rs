use crate::helpers::*;
use crate::ids::INTIMIDATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Intimidation: Creatures you control have fear. (They can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INTIMIDATION, "Intimidation", "{2}{B}{B}{B}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Fear))
}
