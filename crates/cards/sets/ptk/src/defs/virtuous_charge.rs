use crate::helpers::*;
use crate::ids::VIRTUOUS_CHARGE;
use mtg_engine_core::card::CardDefinition;

// Virtuous Charge: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIRTUOUS_CHARGE, "Virtuous Charge", "{2}{W}")
        .spell(vec![], pump_team(1, 1))
}
