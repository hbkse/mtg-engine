use crate::helpers::*;
use crate::ids::RELUCTANT_ROLE_MODEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Reluctant Role Model: Survival — At the beginning of your second main phase, if this creature is tapped, put a flying, lifelink, or +1/+1 counter on it.
// Whenever this creature or another creature you control dies, if it had counters on it, put those counters on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELUCTANT_ROLE_MODEL,
        "Reluctant Role Model",
        "{1}{W}",
        &["Human", "Survivor"],
        2,
        2,
    )
    .with_ability(survival(
        vec![],
        // Rule 608.2d: your choice of the three, made as it resolves.
        Effect::ChoiceOf(vec![
            put_counters(Objects::This, named("flying"), 1),
            put_counters(Objects::This, named("lifelink"), 1),
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        ]),
        "Survival — At the beginning of your second main phase, if this creature is tapped, put a flying, lifelink, or +1/+1 counter on it.",
    ))
    // Rule 603.4: an intervening "if"; the creature that died is judged as it
    // last existed.
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(this_or(creatures_you_control())),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
            },
            vec![TargetSpec::creature().optional()],
            Effect::PutItsCounters {
                from: Objects::Triggering,
                on: Objects::Target(0),
            },
        )
        .with_text("Whenever this creature or another creature you control dies, if it had counters on it, put those counters on up to one target creature."),
    )
}
