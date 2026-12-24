use crate::helpers::*;
use crate::ids::DESPERATE_CHARGE;
use mtg_engine_core::card::CardDefinition;

// Desperate Charge: Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESPERATE_CHARGE, "Desperate Charge", "{2}{B}")
        .spell(vec![], pump_team(2, 0))
}
