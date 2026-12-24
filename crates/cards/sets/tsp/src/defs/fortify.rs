use crate::helpers::*;
use crate::ids::FORTIFY;
use mtg_engine_core::card::CardDefinition;

// Fortify: Choose one —
// • Creatures you control get +2/+0 until end of turn.
// • Creatures you control get +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORTIFY, "Fortify", "{2}{W}")
        .modal(vec![(vec![], pump_team(2, 0)), (vec![], pump_team(0, 2))])
}
