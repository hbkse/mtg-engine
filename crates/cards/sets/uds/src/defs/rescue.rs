use crate::ids::RESCUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rescue: Return target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESCUE, "Rescue", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
