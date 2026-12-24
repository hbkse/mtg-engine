use crate::helpers::*;
use crate::ids::FRACTAL_HARNESS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
// Fractal Harness: When this Equipment enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it and attach this Equipment to it.
// Whenever equipped creature attacks, double the number of +1/+1 counters on it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FRACTAL_HARNESS, "Fractal Harness", "{X}{2}{G}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
                // Rule 107.3m: the X of the spell it was.
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ValueOfX,
                    },
                },
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it and attach this Equipment to it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::DoubleCounters {
                    on: Objects::Triggering,
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            )
            .with_text("Whenever equipped creature attacks, double the number of +1/+1 counters on it."),
        )
}
