use crate::helpers::*;
use crate::ids::SPIDERSILK_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Spidersilk Armor: Creatures you control get +0/+1 and have reach. (They can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIDERSILK_ARMOR, "Spidersilk Armor", "{2}{G}")
        .with_ability(Ability::anthem(creatures_you_control(), 0, 1))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Reach))
}
