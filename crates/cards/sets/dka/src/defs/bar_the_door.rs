use crate::helpers::*;
use crate::ids::BAR_THE_DOOR;
use mtg_engine_core::card::CardDefinition;

// Bar the Door: Creatures you control get +0/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BAR_THE_DOOR, "Bar the Door", "{2}{W}").spell(vec![], pump_team(0, 4))
}
