use crate::helpers::*;
use crate::ids::CRUCIBLE_OF_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Crucible of Fire: Dragon creatures you control get +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRUCIBLE_OF_FIRE, "Crucible of Fire", "{3}{R}").with_ability(
        Ability::anthem(creatures_you_control().subtype("Dragon"), 3, 3),
    )
}
