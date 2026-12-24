use crate::helpers::*;
use crate::ids::LILY_BOWEN_RAGING_GRANDMA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Lily Bowen, Raging Grandma: Vigilance
// Lily Bowen enters with two +1/+1 counters on it.
// At the beginning of your upkeep, double the number of +1/+1 counters on Lily Bowen if its power is 16 or less. Otherwise, remove all but one +1/+1 counter from it, then you gain 1 life for each +1/+1 counter removed this way.
pub fn card() -> CardDefinition {
    let quantity = |what: Quantity| Amount::Quantity {
        of: Objects::This,
        what,
    };
    CardDefinition::creature(LILY_BOWEN_RAGING_GRANDMA, "Lily Bowen, Raging Grandma", "{3}{G}", &["Mutant", "Warrior"], 0, 0)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: quantity(Quantity::Power),
                        n: 17,
                    },
                    Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::at_least_zero(Amount::Plus(
                                Box::new(quantity(Quantity::Counters(CounterKind::PlusOnePlusOne))),
                                -1,
                            )),
                        }
                        .named("removed"),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::named("removed"),
                        },
                    ]),
                    Effect::DoubleCounters {
                        on: Objects::This,
                        counter: Some(CounterKind::PlusOnePlusOne),
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, double the number of +1/+1 counters on Lily Bowen if its power is 16 or less. Otherwise, remove all but one +1/+1 counter from it, then you gain 1 life for each +1/+1 counter removed this way."),
        )
}
