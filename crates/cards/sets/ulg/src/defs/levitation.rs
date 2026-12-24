use crate::helpers::*;
use crate::ids::LEVITATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Levitation: Creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEVITATION, "Levitation", "{2}{U}{U}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Flying))
}
