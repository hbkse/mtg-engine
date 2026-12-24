use crate::helpers::*;
use crate::ids::CHARGE;
use mtg_engine_core::card::CardDefinition;

// Charge: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHARGE, "Charge", "{W}").spell(vec![], pump_team(1, 1))
}
