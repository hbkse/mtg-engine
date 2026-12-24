use crate::ids::BURST_OF_ENERGY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Burst of Energy: Untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURST_OF_ENERGY, "Burst of Energy", "{W}").spell(
        vec![TargetSpec::permanent()],
        Effect::Untap(Objects::Target(0)),
    )
}
