use crate::helpers::*;
use crate::ids::ROC_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Roc Hatchling: This creature enters with four shell counters on it.
// At the beginning of your upkeep, remove a shell counter from this creature.
// As long as this creature has no shell counters on it, it gets +3/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROC_HATCHLING, "Roc Hatchling", "{R}", &["Bird"], 0, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("shell"),
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("shell"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "At the beginning of your upkeep, remove a shell counter from this creature.",
            ),
        )
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(named("shell")),
            })),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(named("shell")),
            })),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}
