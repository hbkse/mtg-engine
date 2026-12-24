use crate::ids::EMPEROR_CROCODILE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Emperor Crocodile: When you control no other creatures, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPEROR_CROCODILE,
        "Emperor Crocodile",
        "{3}{G}",
        &["Crocodile"],
        5,
        5,
    )
    .with_ability(
        // Rule 603.8: a state trigger.
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control().other()),
                    what: Aggregate::Count,
                },
                n: 1,
            }))),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no other creatures, sacrifice this creature."),
    )
}
