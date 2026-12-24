use crate::helpers::*;
use crate::ids::BURN_BRIGHT;
use mtg_engine_core::card::CardDefinition;

// Burn Bright: Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURN_BRIGHT, "Burn Bright", "{2}{R}").spell(vec![], pump_team(2, 0))
}
