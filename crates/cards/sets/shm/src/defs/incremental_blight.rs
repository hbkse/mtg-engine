use crate::ids::INCREMENTAL_BLIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Incremental Blight: Put a -1/-1 counter on target creature, two -1/-1 counters on another target creature, and three -1/-1 counters on a third target creature.
pub fn card() -> CardDefinition {
    let counters = |target: usize, n: i32| Effect::PutCounters {
        on: Objects::Target(target),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(n),
    };
    CardDefinition::sorcery(INCREMENTAL_BLIGHT, "Incremental Blight", "{3}{B}{B}").spell(
        // Three different creatures (115.3).
        vec![
            TargetSpec::creature().each_different(),
            TargetSpec::creature().each_different(),
            TargetSpec::creature().each_different(),
        ],
        Effect::seq(vec![counters(0, 1), counters(1, 2), counters(2, 3)]),
    )
}
