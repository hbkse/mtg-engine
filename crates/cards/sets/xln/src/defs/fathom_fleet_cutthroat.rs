use crate::ids::FATHOM_FLEET_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Fathom Fleet Cutthroat: When this creature enters, destroy target creature an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_FLEET_CUTTHROAT,
        "Fathom Fleet Cutthroat",
        "{3}{B}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // "Was dealt damage": the object the damage event is about.
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature an opponent controls that was dealt damage this turn."),
    )
}
