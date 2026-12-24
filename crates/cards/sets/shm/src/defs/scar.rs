use crate::ids::SCAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Scar: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCAR, "Scar", "{B/R}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(1),
        },
    )
}
