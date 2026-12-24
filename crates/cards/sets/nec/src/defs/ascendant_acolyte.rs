use crate::helpers::*;
use crate::ids::ASCENDANT_ACOLYTE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ascendant Acolyte: This creature enters with a +1/+1 counter on it for each +1/+1 counter among other creatures you control.
// At the beginning of your upkeep, double the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASCENDANT_ACOLYTE,
        "Ascendant Acolyte", "{4}{G}", &["Human", "Monk"], 1, 1)
    // Rule 614.12: counted before it enters, so counters that creatures
    // entering with it would have don't count (ruling).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control().other()),
            what: Aggregate::TotalCounters(CounterKind::PlusOnePlusOne),
        },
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
}
