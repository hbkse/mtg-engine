use crate::helpers::*;
use crate::ids::OCHRE_JELLY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Ochre Jelly: Trample
// This creature enters with X +1/+1 counters on it.
// Split — When this creature dies, if it had two or more +1/+1 counters on it, create a token that's a copy of it at the beginning of the next end step. The token enters with half that many +1/+1 counters on it, rounded down.
pub fn card() -> CardDefinition {
    // Rule 603.10a: the counters it had as it last existed.
    let had = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(OCHRE_JELLY, "Ochre Jelly", "{X}{G}", &["Ooze"], 0, 0)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            // Rules 603.4 / 603.7c / 707.9e / 107.1a.
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::AmountAtLeast { amount: had(), n: 2 },
                vec![],
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    token_copy(
                        Objects::This,
                        CopyExceptions::default().entering_with(
                            CounterKind::PlusOnePlusOne,
                            Amount::Half {
                                of: Box::new(had()),
                                round_up: false,
                            },
                        ),
                    ),
                ),
            )
            .with_text("Split — When this creature dies, if it had two or more +1/+1 counters on it, create a token that's a copy of it at the beginning of the next end step. The token enters with half that many +1/+1 counters on it, rounded down."),
        )
}
