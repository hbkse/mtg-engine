use crate::helpers::*;
use crate::ids::VOID_SNARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Void Snare: Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOID_SNARE, "Void Snare", "{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
