use crate::ids::NEEDLETOOTH_PACK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Needletooth Pack: Morbid — At the beginning of your end step, if a creature died this turn, put two +1/+1 counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEEDLETOOTH_PACK,
        "Needletooth Pack",
        "{3}{G}{G}",
        &["Dinosaur"],
        4,
        5,
    )
    .with_ability(Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::creature_died_this_turn(),
        vec![TargetSpec::creature().you_control()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        },
    ).with_text("Morbid — At the beginning of your end step, if a creature died this turn, put two +1/+1 counters on target creature you control."))
}
