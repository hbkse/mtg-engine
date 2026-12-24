use crate::ids::SWIFT_RESPONSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swift Response: Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWIFT_RESPONSE, "Swift Response", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::Destroy(Objects::Target(0)),
    )
}
