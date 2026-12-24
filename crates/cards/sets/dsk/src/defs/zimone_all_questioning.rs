use crate::helpers::{count, token};
use crate::ids::ZIMONE_ALL_QUESTIONING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Zimone, All-Questioning: At the beginning of your end step, if a land entered the battlefield under your control this turn and you control a prime number of lands, create Primo, the Indivisible, a legendary 0/0 green and blue Fractal creature token, then put that many +1/+1 counters on it. (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, and 31 are prime numbers.)
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        ZIMONE_ALL_QUESTIONING,
        "Zimone, All-Questioning",
        "{1}{G}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::All(vec![
                Condition::Happened {
                    // Rule 110.2: under your control as it entered.
                    event: EventFilter::enters(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )
                    .by(Who::You),
                    window: Window::ThisTurn,
                },
                Condition::AmountIsPrime(lands()),
            ]),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("dsk", token_ids::PRIMO_THE_INDIVISIBLE), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: lands(),
                },
            ]),
        )
        .with_text("At the beginning of your end step, if a land entered the battlefield under your control this turn and you control a prime number of lands, create Primo, the Indivisible, a legendary 0/0 green and blue Fractal creature token, then put that many +1/+1 counters on it."),
    )
}
