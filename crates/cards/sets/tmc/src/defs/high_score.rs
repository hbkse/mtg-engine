use crate::helpers::*;
use crate::ids::HIGH_SCORE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// High Score: If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead.
// At the beginning of your end step, draw a card if you control a creature with the greatest power among creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIGH_SCORE, "High Score", "{2}{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                creatures_you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::plus(1),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::when(
                    // "The greatest power": no creature has more (ties count).
                    Condition::All(vec![
                        you_control_one(creatures_you_control()),
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::Aggregate {
                                    over: Objects::Matching(creatures_you_control()),
                                    what: Aggregate::GreatestPower,
                                }),
                                Box::new(Amount::Aggregate {
                                    over: Objects::Matching(ObjectFilter::creature()),
                                    what: Aggregate::GreatestPower,
                                }),
                            ),
                            n: 0,
                        },
                    ]),
                    Effect::draw(1),
                ),
            )
            .with_text("At the beginning of your end step, draw a card if you control a creature with the greatest power among creatures on the battlefield."),
        )
}
