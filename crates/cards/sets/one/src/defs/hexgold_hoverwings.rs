use crate::helpers::*;
use crate::ids::HEXGOLD_HOVERWINGS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hexgold Hoverwings: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature has flying.
// Creatures you control that are equipped get +1/+0.
// Equip {2}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEXGOLD_HOVERWINGS, "Hexgold Hoverwings", "{3}{W}", "{2}{W}")
        .with_ability(for_mirrodin())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::anthem(
            creatures_you_control().equipped(true),
            1,
            0,
        ))
}
