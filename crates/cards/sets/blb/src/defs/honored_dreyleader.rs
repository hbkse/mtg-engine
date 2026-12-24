use crate::helpers::*;
use crate::ids::HONORED_DREYLEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Honored Dreyleader: Trample
// When this creature enters, put a +1/+1 counter on it for each other Squirrel and/or Food you control.
// Whenever another Squirrel or Food you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let squirrel_or_food = || {
        ObjectFilter::permanent().you_control().other().any_of(vec![
            ObjectFilter::permanent().subtype("Squirrel"),
            ObjectFilter::permanent().subtype("Food"),
        ])
    };
    CardDefinition::creature(
        HONORED_DREYLEADER,
        "Honored Dreyleader",
        "{2}{G}",
        &["Squirrel", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: count(squirrel_or_food()),
            },
        )
        .with_text("When this creature enters, put a +1/+1 counter on it for each other Squirrel and/or Food you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(squirrel_or_food()),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another Squirrel or Food you control enters, put a +1/+1 counter on this creature."),
    )
}
