use crate::helpers::*;
use crate::ids::INSPIRING_LEADER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Inspiring Leader: Commander creatures you own have "Creature tokens you control get +2/+2."
pub fn card() -> CardDefinition {
    background(INSPIRING_LEADER, "Inspiring Leader", "{2}{W}").with_ability(
        commander_creatures_have(Ability::anthem(creatures_you_control().token(true), 2, 2)),
    )
}
