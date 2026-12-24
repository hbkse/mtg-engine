use crate::ids::NORNS_INQUISITOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Norn's Inquisitor: When this creature enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Whenever a permanent you control transforms into a Phyrexian, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORNS_INQUISITOR,
        "Norn's Inquisitor",
        "{1}{W}",
        &["Phyrexian", "Knight"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::incubate(Amount::Fixed(2)))
            .with_text("When this creature enters, incubate 2."),
    )
    // Ruling: it triggers when the permanent transforms either way, as long
    // as it's a Phyrexian afterwards.
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Transformed)
                    .object(ObjectFilter::permanent().you_control().subtype("Phyrexian")),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a permanent you control transforms into a Phyrexian, put a +1/+1 counter on it."),
    )
}
