use crate::helpers::*;
use crate::ids::CUMBER_STONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Cumber Stone: Creatures your opponents control get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CUMBER_STONE, "Cumber Stone", "{3}{U}").with_ability(Ability::anthem(
        opponents_creatures(),
        -1,
        0,
    ))
}
