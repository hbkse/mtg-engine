use crate::ids::UPHEAVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Upheaval: Return all permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UPHEAVAL, "Upheaval", "{4}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent())),
    )
}
