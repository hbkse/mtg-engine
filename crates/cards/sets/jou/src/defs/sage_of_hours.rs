use crate::helpers::*;
use crate::ids::SAGE_OF_HOURS;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sage of Hours: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
// Remove all +1/+1 counters from this creature: For each five counters removed this way, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_HOURS,
        "Sage of Hours",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it."),
    )
    // Rules 122.1 / 107.3c: "all" is fixed as it's activated, before the
    // cost is paid: X is the number removed.
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveXCounters(CounterKind::PlusOnePlusOne)],
            vec![],
            Effect::Repeat {
                times: Amount::DividedBy {
                    of: Box::new(Amount::X),
                    divisor: 5,
                    round_up: false,
                },
                effect: Box::new(Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                }),
            },
        )
        .with_x_is(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        })
        .with_text("Remove all +1/+1 counters from this creature: For each five counters removed this way, take an extra turn after this one."),
    )
}
