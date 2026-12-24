use crate::helpers::*;
use crate::ids::DRAGONWING_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dragonwing Glider: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +2/+2 and has flying and haste.
// Equip {3}{R}{R}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        DRAGONWING_GLIDER,
        "Dragonwing Glider",
        "{3}{R}{R}",
        "{3}{R}{R}",
    )
    .with_ability(for_mirrodin())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
