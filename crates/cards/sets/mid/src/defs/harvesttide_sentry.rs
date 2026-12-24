use crate::helpers::*;
use crate::ids::HARVESTTIDE_SENTRY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Harvesttide Sentry: Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature can't be blocked by creatures with power 2 or less this turn.
pub fn card() -> CardDefinition {
    let coven = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
        n: 3,
    };
    CardDefinition::creature(
        HARVESTTIDE_SENTRY,
        "Harvesttide Sentry",
        "{1}{G}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            coven(),
            vec![],
            Effect::restrict(
                Objects::This,
                Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
            ),
        )
        .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature can't be blocked by creatures with power 2 or less this turn."),
    )
}
