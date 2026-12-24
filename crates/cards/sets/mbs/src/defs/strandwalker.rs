use crate::helpers::*;
use crate::ids::STRANDWALKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Strandwalker: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +2/+4 and has reach.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STRANDWALKER, "Strandwalker", "{5}", "{4}")
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 4))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}
