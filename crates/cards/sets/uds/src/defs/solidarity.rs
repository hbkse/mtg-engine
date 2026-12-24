use crate::helpers::*;
use crate::ids::SOLIDARITY;
use mtg_engine_core::card::CardDefinition;

// Solidarity: Creatures you control get +0/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOLIDARITY, "Solidarity", "{3}{W}").spell(vec![], pump_team(0, 5))
}
