use crate::helpers::*;
use crate::ids::BURST_OF_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Burst of Strength: Put a +1/+1 counter on target creature and untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURST_OF_STRENGTH, "Burst of Strength", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
