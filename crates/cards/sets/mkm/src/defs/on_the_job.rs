use crate::helpers::pump_team;
use crate::ids::ON_THE_JOB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// On the Job: Creatures you control get +2/+1 until end of turn. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(ON_THE_JOB, "On the Job", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![pump_team(2, 1), Effect::investigate()]),
    )
}
