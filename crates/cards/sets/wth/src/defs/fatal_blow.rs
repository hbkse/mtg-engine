use crate::ids::FATAL_BLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Fatal Blow: Destroy target creature that was dealt damage this turn. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATAL_BLOW, "Fatal Blow", "{B}").spell(
        // "Was dealt damage": the object the damage event is about.
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
