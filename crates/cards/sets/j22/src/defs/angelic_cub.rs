use crate::helpers::*;
use crate::ids::ANGELIC_CUB;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Angelic Cub: Whenever this creature becomes the target of a spell or ability for the first time each turn, put a +1/+1 counter on it.
// As long as this creature has three or more +1/+1 counters on it, it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGELIC_CUB, "Angelic Cub", "{1}{W}", &["Cat", "Angel"], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any)
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            plus_one_counter(Objects::This),
        ).with_text("Whenever this creature becomes the target of a spell or ability for the first time each turn, put a +1/+1 counter on it."))
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                n: 3,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}
