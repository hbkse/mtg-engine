use crate::ids::ORZHOV_EUTHANIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Orzhov Euthanist: Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, destroy target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORZHOV_EUTHANIST,
        "Orzhov Euthanist",
        "{2}{B}",
        &["Human", "Assassin"],
        2,
        2,
    )
    .with_ability(Ability::haunt())
    .when_enters_or_haunted_dies(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
        )],
        Effect::Destroy(Objects::Target(0)),
        "When this creature enters or the creature it haunts dies, destroy target creature that was dealt damage this turn.",
    )
}
