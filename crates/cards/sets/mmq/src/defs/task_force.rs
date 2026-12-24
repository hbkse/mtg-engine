use crate::ids::TASK_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Task Force: Whenever this creature becomes the target of a spell or ability, it gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TASK_FORCE, "Task Force", "{2}{W}", &["Human", "Rebel"], 1, 3).with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any),
            ),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(3),
            },
        )
        .with_text("Whenever this creature becomes the target of a spell or ability, it gets +0/+3 until end of turn."),
    )
}
