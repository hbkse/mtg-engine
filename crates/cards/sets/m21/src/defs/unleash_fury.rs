use crate::ids::UNLEASH_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unleash Fury: Double the power of target creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNLEASH_FURY, "Unleash Fury", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::double_power(Objects::Target(0)),
    )
}
