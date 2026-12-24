use crate::helpers::*;
use crate::ids::HOMARID;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Homarid: This creature enters with a tide counter on it.
// At the beginning of your upkeep, put a tide counter on this creature.
// As long as there is exactly one tide counter on this creature, it gets -1/-1.
// As long as there are exactly three tide counters on this creature, it gets +1/+1.
// Whenever there are four or more tide counters on this creature, remove all tide counters from it.
pub fn card() -> CardDefinition {
    let tide = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("tide")),
    };
    let bonus = |n: i32, change: i32| {
        Ability::as_long_as(
            Condition::AmountEquals { amount: tide(), n },
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(change),
                toughness: Amount::Fixed(change),
            },
        )
    };
    CardDefinition::creature(HOMARID, "Homarid", "{2}{U}", &["Homarid"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("tide"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("tide"), 1),
            )
            .with_text("At the beginning of your upkeep, put a tide counter on this creature."),
        )
        .with_ability(bonus(1, -1))
        .with_ability(bonus(3, 1))
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: tide(),
                    n: 4,
                }),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("tide"),
                    count: tide(),
                },
            )
            .with_text("Whenever there are four or more tide counters on this creature, remove all tide counters from it."),
        )
}
