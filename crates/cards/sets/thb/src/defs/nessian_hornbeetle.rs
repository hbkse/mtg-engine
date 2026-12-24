use crate::helpers::*;
use crate::ids::NESSIAN_HORNBEETLE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Nessian Hornbeetle: At the beginning of combat on your turn, if you control another creature with power 4 or greater, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NESSIAN_HORNBEETLE,
        "Nessian Hornbeetle",
        "{1}{G}",
        &["Insect"],
        2,
        2,
    )
    .with_ability(Ability::triggered_if(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control().other().min_power(4)),
                what: Aggregate::Count,
            },
            n: 1,
        },
        vec![],
        Effect::plus_one_counters_on_self(1),
    ).with_text("At the beginning of combat on your turn, if you control another creature with power 4 or greater, put a +1/+1 counter on this creature."))
}
