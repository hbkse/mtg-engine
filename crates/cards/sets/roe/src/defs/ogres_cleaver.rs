use crate::ids::OGRES_CLEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ogre's Cleaver: Equipped creature gets +5/+0.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(OGRES_CLEAVER, "Ogre's Cleaver", "{2}", "{5}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 5, 0))
}
