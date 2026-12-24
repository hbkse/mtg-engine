use crate::helpers::*;
use crate::ids::KNIGHTHOOD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Knighthood: Creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KNIGHTHOOD, "Knighthood", "{2}{W}")
        .with_ability(Ability::grant(creatures_you_control(), FirstStrike))
}
