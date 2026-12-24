use crate::helpers::*;
use crate::ids::INFINITE_HOURGLASS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Infinite Hourglass: At the beginning of your upkeep, put a time counter on this artifact.
// All creatures get +1/+0 for each time counter on this artifact.
// {3}: Remove a time counter from this artifact. Any player may activate this ability but only during any upkeep step.
pub fn card() -> CardDefinition {
    let time = || CounterKind::Named("time".into());
    CardDefinition::artifact(INFINITE_HOURGLASS, "Infinite Hourglass", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, time(), 1),
            )
            .with_text("At the beginning of your upkeep, put a time counter on this artifact."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature(),
            power: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(time()),
            },
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            // Rule 602.1b: any player may activate it, only during an upkeep.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                condition: Some(Condition::DuringStep(Step::Upkeep)),
                ..ActivatedAbility::new(
                    vec![mana("{3}")],
                    vec![],
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: time(),
                        count: Amount::Fixed(1),
                    },
                )
            })
            .with_text("{3}: Remove a time counter from this artifact. Any player may activate this ability but only during any upkeep step."),
        )
}
