use crate::helpers::*;
use crate::ids::SICKLESLICER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sickleslicer: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +2/+2.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SICKLESLICER, "Sickleslicer", "{3}", "{4}")
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
