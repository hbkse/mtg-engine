use crate::ids::PRIMORDIAL_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Primordial Hydra: This creature enters with X +1/+1 counters on it.
// At the beginning of your upkeep, double the number of +1/+1 counters on this creature.
// This creature has trample as long as it has ten or more +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMORDIAL_HYDRA,
        "Primordial Hydra",
        "{X}{G}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DoubleCounters {
                on: Objects::This,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("At the beginning of your upkeep, double the number of +1/+1 counters on this creature."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 10,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Trample)),
        },
    ))
}
