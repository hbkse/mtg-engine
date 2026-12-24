use crate::helpers::*;
use crate::ids::WARRIORS_CHARGE;
use mtg_engine_core::card::CardDefinition;

// Warrior's Charge: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WARRIORS_CHARGE, "Warrior's Charge", "{2}{W}")
        .spell(vec![], pump_team(1, 1))
}
