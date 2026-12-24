use crate::ids::UNSUBSTANTIATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Unsubstantiate: Return target spell or creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNSUBSTANTIATE, "Unsubstantiate", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), ObjectFilter::creature()]),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
