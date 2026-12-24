use crate::ids::THRIVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Thrive: Put a +1/+1 counter on each of X target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THRIVE, "Thrive", "{X}{G}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::PutCounters {
            on: Objects::EachTarget,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}
