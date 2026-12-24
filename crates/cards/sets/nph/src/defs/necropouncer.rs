use crate::helpers::*;
use crate::ids::NECROPOUNCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Necropouncer: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +3/+1 and has haste.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NECROPOUNCER, "Necropouncer", "{6}", "{2}")
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
