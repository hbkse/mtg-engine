use crate::helpers::*;
use crate::ids::VENSERS_DIFFUSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Venser's Diffusion: Return target nonland permanent or suspended card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VENSERS_DIFFUSION, "Venser's Diffusion", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![nonland_permanent(), ObjectFilter::suspended()]),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
