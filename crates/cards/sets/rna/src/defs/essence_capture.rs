use crate::helpers::*;
use crate::ids::ESSENCE_CAPTURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Essence Capture: Counter target creature spell. Put a +1/+1 counter on up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_CAPTURE, "Essence Capture", "{U}{U}").spell(
        vec![
            TargetSpec::creature_spell(),
            TargetSpec::creature().you_control().optional(),
        ],
        Effect::seq(vec![
            Effect::counter(0),
            plus_one_counter(Objects::Target(1)),
        ]),
    )
}
