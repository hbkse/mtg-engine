use crate::ids::EXPERIMENT_ONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Experiment One: Evolve
// Remove two +1/+1 counters from this creature: Regenerate it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPERIMENT_ONE,
        "Experiment One",
        "{G}",
        &["Human", "Ooze"],
        1,
        1,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 2,
            }],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Remove two +1/+1 counters from this creature: Regenerate it."),
    )
}
