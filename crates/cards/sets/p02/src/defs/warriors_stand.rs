use crate::helpers::*;
use crate::ids::WARRIORS_STAND;
use mtg_engine_core::card::CardDefinition;

// Warrior's Stand: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARRIORS_STAND, "Warrior's Stand", "{1}{W}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(vec![], pump_team(2, 2))
}
