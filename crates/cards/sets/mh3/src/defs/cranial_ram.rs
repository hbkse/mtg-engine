use crate::helpers::{artifacts_you_control, living_weapon};
use crate::ids::CRANIAL_RAM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Cranial Ram: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +X/+1, where X is the number of artifacts you control.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CRANIAL_RAM, "Cranial Ram", "{B}{R}", "{2}")
        .with_ability(living_weapon())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(1),
        }))
}
