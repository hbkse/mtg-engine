use crate::helpers::*;
use crate::ids::WILLOWDUSK_ESSENCE_SEER;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
// Willowdusk, Essence Seer: {1}, {T}: Choose another target creature. Put a number of +1/+1 counters on it equal to the amount of life you gained this turn or the amount of life you lost this turn, whichever is greater. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let gained = Amount::life_gained_this_turn;
    let lost = || Amount::SumEvents {
        event: EventFilter::life_lost(Who::You),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(WILLOWDUSK_ESSENCE_SEER, "Willowdusk, Essence Seer", "{1}{B}{G}", &["Dryad", "Druid"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature().other()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    // "Whichever is greater."
                    count: Amount::IfElse {
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(Box::new(gained()), Box::new(lost())),
                            n: 0,
                        }),
                        then: Box::new(gained()),
                        otherwise: Box::new(lost()),
                    },
                },
            )
            .with_text("{1}, {T}: Choose another target creature. Put a number of +1/+1 counters on it equal to the amount of life you gained this turn or the amount of life you lost this turn, whichever is greater. Activate only as a sorcery."),
        )
}
