use crate::ids::GET_THE_POINT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Get the Point: Destroy target creature. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GET_THE_POINT, "Get the Point", "{3}{B}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(1)]),
    )
}
