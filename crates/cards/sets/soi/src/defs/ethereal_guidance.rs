use crate::helpers::*;
use crate::ids::ETHEREAL_GUIDANCE;
use mtg_engine_core::card::*;

// Ethereal Guidance: Creatures you control get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ETHEREAL_GUIDANCE, "Ethereal Guidance", "{2}{W}")
        .spell(vec![], pump_team(2, 1))
}
