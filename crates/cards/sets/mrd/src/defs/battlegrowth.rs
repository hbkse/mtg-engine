use crate::ids::BATTLEGROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Battlegrowth: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLEGROWTH, "Battlegrowth", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}
