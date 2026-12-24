use crate::helpers::*;
use crate::ids::UNEXPECTED_FANGS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unexpected Fangs: Put a +1/+1 counter and a lifelink counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNEXPECTED_FANGS, "Unexpected Fangs", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_counter(0),
            put_counters(Objects::Target(0), named("lifelink"), 1),
        ]),
    )
}
