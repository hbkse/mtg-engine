use crate::helpers::*;
use crate::ids::SICKBAY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Sickbay: Whenever a creature you control enters, you gain 1 life.
// At the beginning of combat on your turn, put X +1/+1 counters on target creature you control, where X is one plus the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SICKBAY, "Sickbay", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature you control enters, you gain 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Plus(
                        Box::new(Amount::SumEvents {
                            event: EventFilter::life_gained(Who::You),
                            window: Window::ThisTurn,
                        }),
                        1,
                    ),
                },
            )
            .with_text("At the beginning of combat on your turn, put X +1/+1 counters on target creature you control, where X is one plus the amount of life you gained this turn."),
        )
}
