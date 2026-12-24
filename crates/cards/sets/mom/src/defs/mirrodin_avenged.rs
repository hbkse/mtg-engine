use crate::ids::MIRRODIN_AVENGED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Mirrodin Avenged: Destroy target creature that was dealt damage this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRRODIN_AVENGED, "Mirrodin Avenged", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
        )],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
