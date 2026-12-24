use crate::helpers::*;
use crate::ids::DUELING_COACH;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Dueling Coach: When this creature enters, put a +1/+1 counter on target creature.
// {4}{W}, {T}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUELING_COACH,
        "Dueling Coach",
        "{3}{W}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}"), Cost::Tap],
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(
                    creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                ),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{4}{W}, {T}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it."),
    )
}
