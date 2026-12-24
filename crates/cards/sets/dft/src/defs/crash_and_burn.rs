use crate::helpers::*;
use crate::ids::CRASH_AND_BURN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crash and Burn: Choose one —
// • Destroy target Vehicle.
// • Crash and Burn deals 6 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRASH_AND_BURN, "Crash and Burn", "{3}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Vehicle"),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(6, 0),
        ),
    ])
}
