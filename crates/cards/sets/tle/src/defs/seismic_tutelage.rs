use crate::helpers::*;
use crate::ids::SEISMIC_TUTELAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Seismic Tutelage: Enchant creature
// When this Aura enters, put a +1/+1 counter on enchanted creature.
// Whenever enchanted creature attacks, double the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SEISMIC_TUTELAGE,
        "Seismic Tutelage",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            plus_one_counter(Objects::Attached),
        )
        .with_text("When this Aura enters, put a +1/+1 counter on enchanted creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::DoubleCounters {
                on: Objects::Triggering,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text(
            "Whenever enchanted creature attacks, double the number of +1/+1 counters on it.",
        ),
    )
}
