use crate::helpers::*;
use crate::ids::COURAGE_IN_CRISIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Courage in Crisis: Put a +1/+1 counter on target creature, then proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COURAGE_IN_CRISIS, "Courage in Crisis", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::Proliferate,
        ]),
    )
}
