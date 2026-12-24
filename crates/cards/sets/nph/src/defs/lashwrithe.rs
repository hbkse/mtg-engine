use crate::helpers::*;
use crate::ids::LASHWRITHE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lashwrithe: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1 for each Swamp you control.
// Equip {B/P}{B/P} ({B/P} can be paid with either {B} or 2 life.)
pub fn card() -> CardDefinition {
    let swamps = || count(ObjectFilter::permanent().subtype("Swamp").you_control());
    CardDefinition::equipment(LASHWRITHE, "Lashwrithe", "{4}", "{B/P}{B/P}")
        .with_ability(living_weapon())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: swamps(),
            toughness: swamps(),
        }))
}
