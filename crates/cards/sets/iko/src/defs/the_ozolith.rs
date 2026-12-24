use crate::helpers::*;
use crate::ids::THE_OZOLITH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// The Ozolith: Whenever a creature you control leaves the battlefield, if it had counters on it, put those counters on The Ozolith.
// At the beginning of combat on your turn, if The Ozolith has counters on it, you may move all counters from The Ozolith onto target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_OZOLITH, "The Ozolith", "{1}")
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::leaves_battlefield(creatures_you_control()),
                // Rule 122.8: as it last existed.
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
                },
                vec![],
                Effect::PutItsCounters {
                    from: Objects::Triggering,
                    on: Objects::This,
                },
            )
            .with_text("Whenever a creature you control leaves the battlefield, if it had counters on it, put those counters on The Ozolith."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_any_counter(),
                },
                vec![TargetSpec::creature()],
                // Rule 122.5: all of them, or none.
                Effect::Optional {
                    effect: Box::new(Effect::MoveAllCounters {
                        from: Objects::This,
                        to: Objects::Target(0),
                    }),
                },
            )
            .with_text("At the beginning of combat on your turn, if The Ozolith has counters on it, you may move all counters from The Ozolith onto target creature."),
        )
}
