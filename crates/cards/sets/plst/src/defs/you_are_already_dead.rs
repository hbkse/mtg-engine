use crate::ids::YOU_ARE_ALREADY_DEAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// You Are Already Dead: Destroy target creature that was dealt damage this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOU_ARE_ALREADY_DEAD, "You Are Already Dead", "{B}").spell(
        // "Was dealt damage": the object the damage event is about.
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
        )],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
