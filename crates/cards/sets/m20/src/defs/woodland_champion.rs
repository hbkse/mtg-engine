use crate::ids::WOODLAND_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Woodland Champion: Whenever one or more tokens you control enter, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_CHAMPION,
        "Woodland Champion",
        "{1}{G}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the simultaneous event; "that many" is
            // the number of tokens that entered.
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().token(true).you_control(),
            )),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever one or more tokens you control enter, put that many +1/+1 counters on this creature."),
    )
}
