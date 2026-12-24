use crate::helpers::*;
use crate::ids::UNSTABLE_MUTATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Unstable Mutation: Enchant creature
// Enchanted creature gets +3/+3.
// At the beginning of the upkeep of enchanted creature's controller, put a -1/-1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNSTABLE_MUTATION,
        "Unstable Mutation",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            put_counters(Objects::Triggering, CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, put a -1/-1 counter on that creature."),
    )
}
