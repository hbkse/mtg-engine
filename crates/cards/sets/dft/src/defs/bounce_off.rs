use crate::helpers::*;
use crate::ids::BOUNCE_OFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bounce Off: Return target creature or Vehicle to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOUNCE_OFF, "Bounce Off", "{U}").spell(
        vec![TargetSpec::object(creature_or_vehicle())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
