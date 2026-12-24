use crate::helpers::*;
use crate::ids::THE_MILLENNIUM_CALENDAR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Millennium Calendar: Whenever you untap one or more permanents during your untap step, put that many time counters on The Millennium Calendar.
// {2}, {T}: Double the number of time counters on The Millennium Calendar.
// When there are 1,000 or more time counters on The Millennium Calendar, sacrifice it and each opponent loses 1,000 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_MILLENNIUM_CALENDAR, "The Millennium Calendar", "{1}")
        .legendary()
        .with_ability(
            // Rule 603.2c: once for all the permanents untapped together.
            Ability::triggered(
                Trigger::During {
                    trigger: Box::new(Trigger::OneOrMore(
                        EventFilter::new(EventKind::Untapped)
                            .object(ObjectFilter::permanent().you_control()),
                    )),
                    step: Step::Untap,
                    yours: true,
                },
                vec![],
                put_counters_amount(),
            )
            .with_text("Whenever you untap one or more permanents during your untap step, put that many time counters on The Millennium Calendar."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::DoubleCounters {
                    on: Objects::This,
                    counter: Some(named("time")),
                },
            )
            .with_text("{2}, {T}: Double the number of time counters on The Millennium Calendar."),
        )
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("time")),
                    },
                    n: 1000,
                }),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    lose(1000, PlayerRef::EachOpponent),
                ]),
            )
            .with_text("When there are 1,000 or more time counters on The Millennium Calendar, sacrifice it and each opponent loses 1,000 life."),
        )
}

fn put_counters_amount() -> Effect {
    Effect::PutCounters {
        on: Objects::This,
        counter: named("time"),
        count: Amount::EventAmount,
    }
}
