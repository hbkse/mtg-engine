use crate::helpers::*;
use crate::ids::TIDAL_INFLUENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tidal Influence: Cast this spell only if no permanents named Tidal Influence are on the battlefield.
// This enchantment enters with a tide counter on it.
// At the beginning of your upkeep, put a tide counter on this enchantment.
// As long as there is exactly one tide counter on this enchantment, all blue creatures get -2/-0.
// As long as there are exactly three tide counters on this enchantment, all blue creatures get +2/+0.
// Whenever there are four or more tide counters on this enchantment, remove all tide counters from it.
pub fn card() -> CardDefinition {
    let tide = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("tide")),
    };
    let current = |n: i32, change: i32| {
        Ability::as_long_as(
            Condition::AmountEquals { amount: tide(), n },
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().color(Color::Blue),
                power: Amount::Fixed(change),
                toughness: Amount::Fixed(0),
            },
        )
    };
    CardDefinition::enchantment(TIDAL_INFLUENCE, "Tidal Influence", "{2}{U}")
        .with_ability(Ability::CastOnly(Condition::Not(Box::new(one_exists(
            ObjectFilter::permanent().named("Tidal Influence"),
        )))))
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
            .with_text("At the beginning of your upkeep, put a tide counter on this enchantment."),
        )
        .with_ability(current(1, -2))
        .with_ability(current(3, 2))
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
            .with_text("Whenever there are four or more tide counters on this enchantment, remove all tide counters from it."),
        )
}
