use crate::helpers::*;
use crate::ids::SHAPE_OF_THE_WIITIGO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Shape of the Wiitigo: Enchant creature
// When this Aura enters, put six +1/+1 counters on enchanted creature.
// At the beginning of your upkeep, put a +1/+1 counter on enchanted creature if it attacked or blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it.
pub fn card() -> CardDefinition {
    let did = |kind| Condition::Happened {
        event: EventFilter::new(kind).object(ObjectFilter::attached()),
        window: Window::SinceYourLastUpkeep,
    };
    CardDefinition::aura(
        SHAPE_OF_THE_WIITIGO,
        "Shape of the Wiitigo",
        "{3}{G}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(plus_one(Objects::Attached, 6))
            .with_text("When this Aura enters, put six +1/+1 counters on enchanted creature."),
    )
    // Rule 503.1: since your last upkeep began.
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                Condition::Any(vec![did(EventKind::Attacked), did(EventKind::Blocks)]),
                plus_one(Objects::Attached, 1),
                Effect::RemoveCounters {
                    from: Objects::Attached,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .with_text("At the beginning of your upkeep, put a +1/+1 counter on enchanted creature if it attacked or blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it."),
    )
}
