use crate::helpers::*;
use crate::ids::FLAYER_HUSK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flayer Husk: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLAYER_HUSK, "Flayer Husk", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::equip("{2}"))
}
