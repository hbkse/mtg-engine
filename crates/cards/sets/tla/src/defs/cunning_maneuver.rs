use crate::helpers::*;
use crate::ids::CUNNING_MANEUVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cunning Maneuver: Target creature gets +3/+1 until end of turn.
// Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUNNING_MANEUVER, "Cunning Maneuver", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 3, 1), create_clue()]),
    )
}
