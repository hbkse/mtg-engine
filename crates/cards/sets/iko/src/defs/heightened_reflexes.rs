use crate::helpers::*;
use crate::ids::HEIGHTENED_REFLEXES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heightened Reflexes: Target creature gets +1/+0 until end of turn. Put a first strike counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEIGHTENED_REFLEXES, "Heightened Reflexes", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            put_counters(Objects::Target(0), named("first strike"), 1),
        ]),
    )
}
