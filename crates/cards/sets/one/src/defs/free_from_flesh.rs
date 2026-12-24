use crate::helpers::*;
use crate::ids::FREE_FROM_FLESH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Free from Flesh: Target creature gets +2/+2 until end of turn. Put two oil counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FREE_FROM_FLESH, "Free from Flesh", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            put_counters(Objects::Target(0), oil(), 2),
        ]),
    )
}
