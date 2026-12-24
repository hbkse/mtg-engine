use crate::helpers::*;
use crate::ids::HYDRAS_GROWTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Hydra's Growth: Enchant creature
// When this Aura enters, put a +1/+1 counter on enchanted creature.
// At the beginning of your upkeep, double the number of +1/+1 counters on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HYDRAS_GROWTH,
        "Hydra's Growth",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Attached))
            .with_text("When this Aura enters, put a +1/+1 counter on enchanted creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::DoubleCounters {
                on: Objects::Attached,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("At the beginning of your upkeep, double the number of +1/+1 counters on enchanted creature."),
    )
}
