use crate::helpers::*;
use crate::ids::SKINWING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skinwing: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +2/+2 and has flying.
// Equip {6}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SKINWING, "Skinwing", "{4}", "{6}")
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
