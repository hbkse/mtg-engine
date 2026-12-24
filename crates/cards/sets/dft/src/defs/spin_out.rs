use crate::helpers::*;
use crate::ids::SPIN_OUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spin Out: Destroy target creature or Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIN_OUT, "Spin Out", "{1}{B}{B}").spell(
        vec![TargetSpec::object(creature_or_vehicle())],
        Effect::Destroy(Objects::Target(0)),
    )
}
