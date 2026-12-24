use crate::ids::CRYSTAL_SLIPPER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Crystal Slipper: Equipped creature gets +1/+0 and has haste.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CRYSTAL_SLIPPER, "Crystal Slipper", "{1}{R}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
}
