use crate::ids::INCREMENTAL_GROWTH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Incremental Growth: Put a +1/+1 counter on target creature, two +1/+1 counters on another target creature, and three +1/+1 counters on a third target creature.
pub fn card() -> CardDefinition {
    let counters = |i: usize, n: i32| Effect::PutCounters {
        on: Objects::Target(i),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(n),
    };
    CardDefinition::sorcery(INCREMENTAL_GROWTH, "Incremental Growth", "{3}{G}{G}").spell(
        vec![
            TargetSpec::creature().each_different(),
            TargetSpec::creature().each_different(),
            TargetSpec::creature().each_different(),
        ],
        Effect::seq(vec![counters(0, 1), counters(1, 2), counters(2, 3)]),
    )
}
