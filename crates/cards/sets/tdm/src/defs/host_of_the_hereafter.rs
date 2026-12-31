use crate::helpers::*;
use crate::ids::HOST_OF_THE_HEREAFTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Host of the Hereafter: This creature enters with two +1/+1 counters on it.
// Whenever this creature or another creature you control dies, if it had counters on it, put its counters on up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOST_OF_THE_HEREAFTER,
        "Host of the Hereafter",
        "{2}{B}{G}",
        &["Zombie", "Warlock"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    // Rule 603.4: an intervening "if"; the creature that died is judged as it
    // last existed.
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(this_or(creatures_you_control())),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
            },
            vec![TargetSpec::creature().you_control().optional()],
            Effect::PutItsCounters {
                from: Objects::Triggering,
                on: Objects::Target(0),
            },
        )
        .with_text("Whenever this creature or another creature you control dies, if it had counters on it, put its counters on up to one target creature you control."),
    )
}
