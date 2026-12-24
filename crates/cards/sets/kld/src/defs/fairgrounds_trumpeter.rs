use crate::helpers::*;
use crate::ids::FAIRGROUNDS_TRUMPETER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Fairgrounds Trumpeter: At the beginning of each end step, if a +1/+1 counter was put on a permanent under your control this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAIRGROUNDS_TRUMPETER,
        "Fairgrounds Trumpeter",
        "{2}{G}",
        &["Elephant"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; "under your control" as the
        // counter was put (rule 122.6, ruling).
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Happened {
                event: EventFilter::new(EventKind::CountersPut)
                    .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne))
                    .with(EventPredicate::ControlledThen(Who::You)),
                window: Window::ThisTurn,
            },
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("At the beginning of each end step, if a +1/+1 counter was put on a permanent under your control this turn, put a +1/+1 counter on this creature."),
    )
}
