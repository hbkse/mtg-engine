use crate::ids::TRAGIC_SLIP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Tragic Slip: Target creature gets -1/-1 until end of turn.
// Morbid — That creature gets -13/-13 until end of turn instead if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAGIC_SLIP, "Tragic Slip", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::creature_died_this_turn(),
            Effect::pump(0, -13, -13),
            Effect::pump(0, -1, -1),
        ),
    )
}
