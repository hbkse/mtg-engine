use crate::helpers::*;
use crate::ids::INSPIRED_CHARGE;
use mtg_engine_core::card::CardDefinition;

// Inspired Charge: Creatures you control get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSPIRED_CHARGE, "Inspired Charge", "{2}{W}{W}")
        .spell(vec![], pump_team(2, 1))
}
