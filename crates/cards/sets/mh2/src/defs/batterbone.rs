use crate::helpers::*;
use crate::ids::BATTERBONE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Batterbone: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1 and has vigilance and lifelink.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BATTERBONE, "Batterbone", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(Ability::equip("{5}"))
}
