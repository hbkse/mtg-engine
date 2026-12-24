use crate::ids::DINOSAUR_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Dinosaur Hunter: Whenever this creature deals damage to a Dinosaur, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DINOSAUR_HUNTER,
        "Dinosaur Hunter",
        "{1}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .object(ObjectFilter::creature().subtype("Dinosaur")),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever this creature deals damage to a Dinosaur, destroy that creature."),
    )
}
