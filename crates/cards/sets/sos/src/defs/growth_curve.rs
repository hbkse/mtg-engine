use crate::ids::GROWTH_CURVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Growth Curve: Put a +1/+1 counter on target creature you control, then double the number of +1/+1 counters on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GROWTH_CURVE, "Growth Curve", "{G}{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        ]),
    )
}
