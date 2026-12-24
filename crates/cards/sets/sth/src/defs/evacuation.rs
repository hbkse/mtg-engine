use crate::ids::EVACUATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Evacuation: Return all creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVACUATION, "Evacuation", "{3}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature())),
    )
}
