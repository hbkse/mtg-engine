use crate::helpers::*;
use crate::ids::WARRIORS_HONOR;
use mtg_engine_core::card::CardDefinition;

// Warrior's Honor: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARRIORS_HONOR, "Warrior's Honor", "{2}{W}")
        .spell(vec![], pump_team(1, 1))
}
