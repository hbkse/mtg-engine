use crate::ids::HUNGER_OF_THE_HOWLPACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Hunger of the Howlpack: Put a +1/+1 counter on target creature.
// Morbid — Put three +1/+1 counters on that creature instead if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUNGER_OF_THE_HOWLPACK, "Hunger of the Howlpack", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::IfElse {
                condition: Box::new(Condition::creature_died_this_turn()),
                then: Box::new(Amount::Fixed(3)),
                otherwise: Box::new(Amount::Fixed(1)),
            },
        },
    )
}
