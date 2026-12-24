use crate::helpers::*;
use crate::ids::PATH_OF_ANGERS_FLAME;
use mtg_engine_core::card::CardDefinition;

// Path of Anger's Flame: Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PATH_OF_ANGERS_FLAME, "Path of Anger's Flame", "{2}{R}")
        .with_subtypes(&["Arcane"])
        .spell(vec![], pump_team(2, 0))
}
