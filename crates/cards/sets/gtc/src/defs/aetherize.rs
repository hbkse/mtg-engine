use crate::ids::AETHERIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aetherize: Return all attacking creatures to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHERIZE, "Aetherize", "{3}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().attacking())),
    )
}
