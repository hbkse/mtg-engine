use crate::helpers::*;
use crate::ids::STEADFASTNESS;
use mtg_engine_core::card::CardDefinition;

// Steadfastness: Creatures you control get +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEADFASTNESS, "Steadfastness", "{1}{W}").spell(vec![], pump_team(0, 3))
}
