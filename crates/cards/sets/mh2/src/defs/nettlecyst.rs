use crate::helpers::*;
use crate::ids::NETTLECYST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nettlecyst: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1 for each artifact and/or enchantment you control.
// Equip {2}
pub fn card() -> CardDefinition {
    let per_permanent = || count(artifact_or_enchantment().you_control());
    CardDefinition::artifact(NETTLECYST, "Nettlecyst", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: per_permanent(),
            toughness: per_permanent(),
        }))
        .with_ability(Ability::equip("{2}"))
}
