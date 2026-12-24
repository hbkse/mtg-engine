use crate::helpers::*;
use crate::ids::SCARE_TACTICS;
use mtg_engine_core::card::CardDefinition;

// Scare Tactics: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCARE_TACTICS, "Scare Tactics", "{B}").spell(vec![], pump_team(1, 0))
}
