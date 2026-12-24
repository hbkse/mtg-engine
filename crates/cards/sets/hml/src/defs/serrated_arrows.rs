use crate::helpers::*;
use crate::ids::SERRATED_ARROWS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serrated Arrows: This artifact enters with three arrowhead counters on it.
// At the beginning of your upkeep, if there are no arrowhead counters on this artifact, sacrifice it.
// {T}, Remove an arrowhead counter from this artifact: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SERRATED_ARROWS, "Serrated Arrows", "{4}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("arrowhead"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("arrowhead")),
                    },
                    n: 1,
                })),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of your upkeep, if there are no arrowhead counters on this artifact, sacrifice it."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("arrowhead"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            )
            .with_text("{T}, Remove an arrowhead counter from this artifact: Put a -1/-1 counter on target creature."),
        )
}
