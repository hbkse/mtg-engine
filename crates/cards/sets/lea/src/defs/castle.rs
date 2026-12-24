use crate::helpers::*;
use crate::ids::CASTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Castle: Untapped creatures you control get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CASTLE, "Castle", "{3}{W}").with_ability(Ability::anthem(
        creatures_you_control().tapped(false),
        0,
        2,
    ))
}
