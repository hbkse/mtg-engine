use crate::helpers::*;
use crate::ids::COLOSSAL_DREADMASK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Colossal Dreadmask: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +6/+6 and has trample.
// Equip {3}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLOSSAL_DREADMASK, "Colossal Dreadmask", "{4}{G}{G}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 6, 6))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::equip("{3}{G}{G}"))
}
