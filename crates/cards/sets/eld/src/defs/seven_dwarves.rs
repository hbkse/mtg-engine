use crate::helpers::*;
use crate::ids::SEVEN_DWARVES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Seven Dwarves: This creature gets +1/+1 for each other creature named Seven Dwarves you control.
// A deck can have up to seven cards named Seven Dwarves.
pub fn card() -> CardDefinition {
    let others = || {
        count(
            ObjectFilter::creature()
                .named("Seven Dwarves")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(SEVEN_DWARVES, "Seven Dwarves", "{1}{R}", &["Dwarf"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: others(),
            toughness: others(),
        }))
}
