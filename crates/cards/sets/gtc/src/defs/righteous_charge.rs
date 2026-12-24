use crate::helpers::*;
use crate::ids::RIGHTEOUS_CHARGE;
use mtg_engine_core::card::CardDefinition;

// Righteous Charge: Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIGHTEOUS_CHARGE, "Righteous Charge", "{1}{W}{W}")
        .spell(vec![], pump_team(2, 2))
}
