use crate::helpers::*;
use crate::ids::RITUAL_OF_HOPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ritual of Hope: Creatures you control get +1/+1 until end of turn.
// Coven — If you control three or more creatures with different powers, creatures you control get +2/+1 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITUAL_OF_HOPE, "Ritual of Hope", "{1}{W}").spell(
        vec![],
        Effect::if_else(coven(), pump_team(2, 1), pump_team(1, 1)),
    )
}
