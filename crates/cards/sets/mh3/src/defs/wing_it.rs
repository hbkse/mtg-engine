use crate::helpers::*;
use crate::ids::WING_IT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wing It: Target creature gets +2/+2 until end of turn. Put a flying counter on it. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WING_IT, "Wing It", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            // Rule 122.1b: the flying counter gives it flying.
            put_counters(Objects::Target(0), named("flying"), 1),
            Effect::scry(1),
        ]),
    )
}
