use crate::ids::COUNTERINTELLIGENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Counterintelligence: Return one or two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COUNTERINTELLIGENCE, "Counterintelligence", "{2}{U}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::creature()).optional(),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
