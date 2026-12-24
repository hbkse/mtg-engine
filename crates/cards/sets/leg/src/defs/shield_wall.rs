use crate::helpers::*;
use crate::ids::SHIELD_WALL;
use mtg_engine_core::card::CardDefinition;

// Shield Wall: Creatures you control get +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIELD_WALL, "Shield Wall", "{1}{W}").spell(vec![], pump_team(0, 2))
}
