use crate::helpers::*;
use crate::ids::BEARDED_AXE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bearded Axe: Equipped creature gets +1/+1 for each Dwarf, Equipment, and/or Vehicle you control.
// Equip {2}
pub fn card() -> CardDefinition {
    let n = || {
        count(ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().subtype("Dwarf"),
            ObjectFilter::permanent().subtype("Equipment"),
            ObjectFilter::permanent().subtype("Vehicle"),
        ]))
    };
    CardDefinition::equipment(BEARDED_AXE, "Bearded Axe", "{2}{R}", "{2}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: n(),
            toughness: n(),
        }),
    )
}
