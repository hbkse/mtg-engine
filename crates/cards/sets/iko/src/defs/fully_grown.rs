use crate::helpers::*;
use crate::ids::FULLY_GROWN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fully Grown: Target creature gets +3/+3 until end of turn. Put a trample counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FULLY_GROWN, "Fully Grown", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            put_counters(Objects::Target(0), named("trample"), 1),
        ]),
    )
}
