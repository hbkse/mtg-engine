use crate::ids::TRAGIC_TRAJECTORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Tragic Trajectory: Target creature gets -2/-2 until end of turn.
// Void — That creature gets -10/-10 until end of turn instead if a nonland permanent left the battlefield this turn or a spell was warped this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAGIC_TRAJECTORY, "Tragic Trajectory", "{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 614.15: "instead" in the spell's own text.
        Effect::if_else(
            Condition::void(),
            Effect::pump(0, -10, -10),
            Effect::pump(0, -2, -2),
        ),
    )
}
