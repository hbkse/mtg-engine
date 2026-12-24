use crate::helpers::*;
use crate::ids::CHORUS_OF_WOE;
use mtg_engine_core::card::CardDefinition;

// Chorus of Woe: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHORUS_OF_WOE, "Chorus of Woe", "{B}").spell(vec![], pump_team(1, 0))
}
