use crate::helpers::*;
use crate::ids::RESOURCEFUL_DEFENSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Resourceful Defense: Whenever a permanent you control leaves the battlefield, if it had counters on it, put those counters on target permanent you control.
// {4}{W}: Move any number of counters from target permanent you control onto a second target permanent you control.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::permanent().you_control();
    CardDefinition::enchantment(RESOURCEFUL_DEFENSE, "Resourceful Defense", "{2}{W}")
        .with_ability(
            Ability::triggered_if(
                Trigger::leaves_battlefield(yours()),
                // Rule 122.8: as it last existed.
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
                },
                vec![TargetSpec::object(yours())],
                Effect::PutItsCounters {
                    from: Objects::Triggering,
                    on: Objects::Target(0),
                },
            )
            .with_text("Whenever a permanent you control leaves the battlefield, if it had counters on it, put those counters on target permanent you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{W}")],
                vec![
                    TargetSpec::object(yours()),
                    TargetSpec::object(yours().other_than_target(0)).separate_word(),
                ],
                Effect::MoveAnyCounters {
                    from: Objects::Target(0),
                    to: Objects::Target(1),
                },
            )
            .with_text("{4}{W}: Move any number of counters from target permanent you control onto a second target permanent you control."),
        )
}
