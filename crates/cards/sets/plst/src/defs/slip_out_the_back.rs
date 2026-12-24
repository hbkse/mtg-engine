use crate::helpers::*;
use crate::ids::SLIP_OUT_THE_BACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Slip Out the Back: Put a +1/+1 counter on target creature. It phases out. (Treat it and anything attached to it as though they don't exist until its controller's next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLIP_OUT_THE_BACK, "Slip Out the Back", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![plus_counter(0), Effect::phase_out(Objects::Target(0))]),
    )
}
