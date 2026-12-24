use crate::helpers::*;
use crate::ids::INVIGORATING_SURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Invigorating Surge: Put a +1/+1 counter on target creature you control, then double the number of +1/+1 counters on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVIGORATING_SURGE, "Invigorating Surge", "{2}{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            plus_counter(0),
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        ]),
    )
}
