use crate::helpers::*;
use crate::ids::GLORIOUS_CHARGE;
use mtg_engine_core::card::CardDefinition;

// Glorious Charge: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLORIOUS_CHARGE, "Glorious Charge", "{1}{W}")
        .spell(vec![], pump_team(1, 1))
}
